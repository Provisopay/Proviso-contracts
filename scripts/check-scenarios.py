#!/usr/bin/env python3
"""Replay scenarios/scenarios.json against a small accounting model.

  check-scenarios.py             replay every scenario; a scenario with no steps fails
  check-scenarios.py --strict    the same; strict is the default
  check-scenarios.py --lenient   skip a scenario with no steps instead of failing

Each step is one contract call; the step format is described by stepFormat in
the JSON file. The model applies the rules in ARCHITECTURE.md 5.4 to 5.7:
a step with expectError must fail with that error and change nothing, every
other step must succeed, the accounting equations must hold after every step,
and the final balances and order status must match expect.

This checks the scenario file, not the contract. The contract tests (C-16)
and the SDK mock (S-04) run the same file for real.

Exit 0 and print one line per scenario on success. Exit 1 and print a message
naming the scenario and the step index on any mismatch, or on a function or
error name that is not in lib.rs or errors.rs. Standard library only.
"""
import copy
import json
import sys
from pathlib import Path

FILE = Path("scenarios/scenarios.json")

# Copied from contracts/org/src/lib.rs. Update both together.
FUNCTIONS = {
    "deposit", "request_withdrawal", "approve_withdrawal", "reconcile",
    "create_budget", "allocate", "deallocate", "set_budget_active",
    "set_member", "set_config", "set_frozen",
    "submit_po", "approve_po", "reject_po", "cancel_po", "acknowledge_po", "decline_po",
    "extend_deadline", "set_payout", "close_po", "seller_close", "refund", "reassign_receiver",
    "submit_delivery", "review_delivery", "escalate", "resolve", "raise_acceptance",
    "drop_dispute", "propose_arbiter", "accept_arbiter",
    "config", "treasury", "member", "budget", "po", "delivery", "withdrawal",
}

# Copied from contracts/org/src/errors.rs. Update both together.
ERRORS = {
    "NotAuthorized", "RoleConflict", "LastAdmin", "InvalidRoles",
    "InvalidAmount", "InvalidLines", "InvalidTime", "InvalidTiers", "InvalidWindow",
    "InvalidAddress", "Overflow",
    "BudgetNotFound", "BudgetInactive", "InsufficientBudget", "InsufficientUnallocated",
    "WithdrawalNotFound", "WithdrawalDone", "Frozen",
    "PoNotFound", "WrongPoStatus", "ApprovalExpired", "AlreadyApproved", "AboveTopTier",
    "DeadlinePassed", "DeadlineNotPassed", "RefundTooLarge",
    "DeliveryNotFound", "WrongDeliveryStatus", "DeliveryUnresolved", "InvalidQuantities",
    "InspectionStillOpen", "ContestWindowClosed", "ArbiterMismatch",
    "NotImplemented",
}

ROLES = {"Admin", "Finance", "Requester", "Approver", "Receiver"}
# Actors and the roles they start with. seller and arbiter are order parties, not members.
MEMBERS = {
    "admin": {"Admin"}, "finance": {"Finance"}, "requester": {"Requester"},
    "approver1": {"Approver"}, "approver2": {"Approver"}, "receiver": {"Receiver"},
    "seller": set(), "arbiter": set(),
}
PARTIES = ("receiver", "seller", "arbiter")
MOVES = ("inspection_window", "contest_window", "delivery_deadline")
STEP_KEYS = {"actor", "action", "args", "expectError", "at", "transferFails", "note"}
MAX_LINES = 10
# expect.orderStatus covers the first order. Later orders are checked here.
OTHER_ORDERS = {"S08": {2: "Pending"}}


class Fail(Exception):
    """The call fails with this contract error name."""


class Bad(Exception):
    """The scenario file is wrong. The message names the problem."""


# --- State and helpers ---

def new_state(start):
    return {
        "allocated": start["allocated"], "available": start["allocated"],
        "reserved": 0, "spent": 0,
        "lines": start["lines"], "tiers": start["tiers"],
        "roles": {name: set(roles) for name, roles in MEMBERS.items()},
        "orders": [],
    }


def need_role(state, actor, role):
    if role not in state["roles"][actor]:
        raise Fail("NotAuthorized")


def need_party(order, actor, party):
    if order[party] != actor:
        raise Fail("NotAuthorized")


def need_status(order, *allowed):
    if order["status"] not in allowed:
        raise Fail("WrongPoStatus")


def get_order(state, args):
    number = args.get("po", 1)
    if not isinstance(number, int) or not 1 <= number <= len(state["orders"]):
        raise Fail("PoNotFound")
    return state["orders"][number - 1]


def open_delivery(order):
    """The last delivery unless it is Final."""
    if order["deliveries"] and order["deliveries"][-1]["status"] != "Final":
        return order["deliveries"][-1]
    return None


def need_delivery(order, *allowed):
    delivery = open_delivery(order)
    if delivery is None:
        raise Fail("DeliveryNotFound")
    if delivery["status"] not in allowed:
        raise Fail("WrongDeliveryStatus")
    return delivery


def quantities(order, args, key):
    values = args.get(key)
    if (not isinstance(values, list) or len(values) != len(order["lines"])
            or not all(isinstance(v, int) and v >= 0 for v in values)):
        raise Fail("InvalidQuantities")
    return values


def leave(state, order, status):
    """Leave Approved or Active. The unpaid amount returns to the budget. 5.6"""
    unpaid = order["total"] - order["paid"]
    state["reserved"] -= unpaid
    state["available"] += unpaid
    order["status"] = status


def pay_accepted(state, order, delivery, final):
    """Raise the open delivery's accepted totals to `final` and pay the increase. 5.9"""
    amount = 0
    for i, line in enumerate(order["lines"]):
        if not delivery["accepted"][i] <= final[i] <= delivery["claimed"][i]:
            raise Fail("InvalidQuantities")
        amount += (final[i] - delivery["accepted"][i]) * line["unitPrice"]
    for i, line in enumerate(order["lines"]):
        line["accepted"] += final[i] - delivery["accepted"][i]
    delivery["accepted"] = list(final)
    order["paid"] += amount
    state["reserved"] -= amount
    state["spent"] += amount
    return amount


def settle(state, order, delivery, if_partial):
    """After a payment: set the delivery status, then close the order if every line is accepted."""
    delivery["status"] = "Final" if delivery["accepted"] == delivery["claimed"] else if_partial
    if all(line["accepted"] == line["quantity"] for line in order["lines"]):
        leave(state, order, "Closed")


# --- Contract functions. Each returns the amount paid. ---

def submit_po(state, actor, args):
    need_role(state, actor, "Requester")
    if actor in PARTIES:
        raise Fail("RoleConflict")
    lines = args.get("lines", state["lines"])
    if not isinstance(lines, list) or not 1 <= len(lines) <= MAX_LINES:
        raise Fail("InvalidLines")
    total = 0
    for line in lines:
        if not isinstance(line, dict):
            raise Fail("InvalidLines")
        quantity, price = line.get("quantity"), line.get("unitPrice")
        if not (isinstance(quantity, int) and isinstance(price, int)
                and quantity > 0 and price > 0):
            raise Fail("InvalidLines")
        total += quantity * price
    tier = next((t for t in state["tiers"] if total <= t["maxAmount"]), None)
    if tier is None:
        raise Fail("AboveTopTier")
    state["orders"].append({
        "status": "Pending", "requester": actor,
        "receiver": "receiver", "seller": "seller", "arbiter": "arbiter", "payout": "seller",
        "lines": [{"quantity": line["quantity"], "unitPrice": line["unitPrice"], "accepted": 0}
                  for line in lines],
        "total": total, "paid": 0, "refunded": 0,
        "approvals": [], "needed": tier["approvals"],
        "deadline_passed": False, "deliveries": [],
    })
    return 0


def approve_po(state, actor, args):
    need_role(state, actor, "Approver")
    order = get_order(state, args)
    need_status(order, "Pending")
    if actor in (order["requester"], order["receiver"]):
        raise Fail("RoleConflict")
    if actor in order["approvals"]:
        raise Fail("AlreadyApproved")
    # Recount only approvers who still hold the role. 5.6
    approvals = [a for a in order["approvals"] if "Approver" in state["roles"][a]] + [actor]
    if len(approvals) >= order["needed"]:
        if state["available"] < order["total"]:
            raise Fail("InsufficientBudget")
        state["available"] -= order["total"]
        state["reserved"] += order["total"]
        order["status"] = "Approved"
    order["approvals"] = approvals
    return 0


def reject_po(state, actor, args):
    need_role(state, actor, "Approver")
    order = get_order(state, args)
    need_status(order, "Pending")
    if actor in (order["requester"], order["receiver"]):
        raise Fail("RoleConflict")
    order["status"] = "Rejected"
    return 0


def cancel_po(state, actor, args):
    order = get_order(state, args)
    if actor != order["requester"] and "Finance" not in state["roles"][actor]:
        raise Fail("NotAuthorized")
    need_status(order, "Pending", "Approved")
    if order["status"] == "Approved":
        leave(state, order, "Cancelled")
    else:
        order["status"] = "Cancelled"
    return 0


def acknowledge_po(state, actor, args):
    order = get_order(state, args)
    need_party(order, actor, "seller")
    need_status(order, "Approved")
    if order["deadline_passed"]:
        raise Fail("DeadlinePassed")
    order["status"] = "Active"
    return 0


def decline_po(state, actor, args):
    order = get_order(state, args)
    need_party(order, actor, "seller")
    need_status(order, "Approved")
    leave(state, order, "Cancelled")
    return 0


def extend_deadline(state, actor, args):
    need_role(state, actor, "Finance")
    order = get_order(state, args)
    need_status(order, "Approved", "Active")
    days = args.get("deadlineDays")
    if not isinstance(days, int) or days <= 0:
        raise Fail("InvalidTime")
    order["deadline_passed"] = False
    return 0


def set_payout(state, actor, args):
    order = get_order(state, args)
    need_party(order, actor, "seller")
    need_status(order, "Approved", "Active")
    payout = args.get("payout")
    if not isinstance(payout, str) or not payout:
        raise Fail("InvalidAddress")
    order["payout"] = payout
    return 0


def close_po(state, actor, args):
    need_role(state, actor, "Finance")
    order = get_order(state, args)
    need_status(order, "Active")
    if not order["deadline_passed"]:
        raise Fail("DeadlineNotPassed")
    if open_delivery(order) is not None:
        raise Fail("DeliveryUnresolved")
    leave(state, order, "Closed")
    return 0


def seller_close(state, actor, args):
    order = get_order(state, args)
    need_party(order, actor, "seller")
    need_status(order, "Active")
    delivery = open_delivery(order)
    if delivery is not None:
        delivery["status"] = "Final"  # at its current accepted amounts. 5.7
    leave(state, order, "Closed")
    return 0


def refund(state, actor, args):
    order = get_order(state, args)
    need_party(order, actor, "seller")
    need_status(order, "Active", "Closed")
    amount = args.get("amount")
    if not isinstance(amount, int) or amount <= 0:
        raise Fail("InvalidAmount")
    if amount > order["paid"] - order["refunded"]:
        raise Fail("RefundTooLarge")
    order["refunded"] += amount
    state["spent"] -= amount
    state["available"] += amount
    return 0


def submit_delivery(state, actor, args):
    order = get_order(state, args)
    need_party(order, actor, "seller")
    need_status(order, "Active")
    if order["deadline_passed"]:
        raise Fail("DeadlinePassed")
    last = open_delivery(order)
    if last is not None and last["status"] != "Contestable":
        raise Fail("DeliveryUnresolved")
    claimed = quantities(order, args, "claimed")
    for i, line in enumerate(order["lines"]):
        if claimed[i] > line["quantity"] - line["accepted"]:
            raise Fail("InvalidQuantities")
    if not any(claimed):
        raise Fail("InvalidQuantities")
    if last is not None:
        last["status"] = "Final"  # submitting waives the contest. 5.7
    order["deliveries"].append({
        "claimed": claimed, "accepted": [0] * len(claimed), "status": "Submitted",
        "inspection_passed": False, "contest_passed": False,
    })
    return 0


def review_delivery(state, actor, args):
    order = get_order(state, args)
    need_party(order, actor, "receiver")
    need_role(state, actor, "Receiver")
    if actor == order["requester"] or actor in order["approvals"]:
        raise Fail("RoleConflict")
    need_status(order, "Active")
    # Late reviews are allowed until the seller escalates. 5.7
    delivery = need_delivery(order, "Submitted")
    accepted = quantities(order, args, "accepted")
    paid = pay_accepted(state, order, delivery, accepted)
    settle(state, order, delivery, "Contestable")
    return paid


def escalate(state, actor, args):
    order = get_order(state, args)
    need_party(order, actor, "seller")
    need_status(order, "Active")
    delivery = need_delivery(order, "Submitted", "Contestable")
    if delivery["status"] == "Submitted" and not delivery["inspection_passed"]:
        raise Fail("InspectionStillOpen")
    if delivery["status"] == "Contestable" and delivery["contest_passed"]:
        raise Fail("ContestWindowClosed")
    delivery["status"] = "Escalated"
    return 0


def resolve(state, actor, args):
    order = get_order(state, args)
    need_party(order, actor, "arbiter")
    need_status(order, "Active")
    delivery = need_delivery(order, "Escalated")
    final = quantities(order, args, "accepted")
    paid = pay_accepted(state, order, delivery, final)
    settle(state, order, delivery, "Final")
    return paid


def raise_acceptance(state, actor, args):
    need_role(state, actor, "Admin")
    order = get_order(state, args)
    if actor == order["requester"]:
        raise Fail("RoleConflict")
    need_status(order, "Active")
    delivery = need_delivery(order, "Escalated")
    final = quantities(order, args, "accepted")
    paid = pay_accepted(state, order, delivery, final)
    settle(state, order, delivery, "Escalated")  # stays open unless fully paid. 5.5
    return paid


def drop_dispute(state, actor, args):
    order = get_order(state, args)
    need_party(order, actor, "seller")
    need_status(order, "Active")
    delivery = need_delivery(order, "Escalated")
    delivery["status"] = "Final"
    return 0


def set_member(state, actor, args):
    need_role(state, actor, "Admin")
    member, roles = args.get("member"), args.get("roles")
    if member not in MEMBERS:
        raise Fail("InvalidAddress")
    if not isinstance(roles, list) or not set(roles) <= ROLES:
        raise Fail("InvalidRoles")
    admins = [name for name, held in state["roles"].items() if "Admin" in held]
    if "Admin" not in roles and admins == [member]:
        raise Fail("LastAdmin")
    state["roles"][member] = set(roles)
    return 0


MODELLED = {f.__name__: f for f in (
    submit_po, approve_po, reject_po, cancel_po, acknowledge_po, decline_po, extend_deadline,
    set_payout, close_po, seller_close, refund, submit_delivery, review_delivery, escalate,
    resolve, raise_acceptance, drop_dispute, set_member)}


# --- Steps ---

def listed(value):
    if value is None:
        return []
    return value if isinstance(value, list) else [value]


def move_time(state, at, args):
    """Apply a step's `at`. Time moves are not transactions, so they stay even if the call fails."""
    if not isinstance(at, dict) or not set(at) <= {"after", "before"}:
        raise Bad("at must be an object with after and/or before")
    try:
        order = get_order(state, args)
    except Fail as e:
        raise Bad(f"at needs an order, but got {e}")
    for name in listed(at.get("after")):
        if name == "delivery_deadline":
            order["deadline_passed"] = True
        elif name in ("inspection_window", "contest_window"):
            delivery = open_delivery(order)
            wanted = "Submitted" if name == "inspection_window" else "Contestable"
            if delivery is None or delivery["status"] != wanted:
                raise Bad(f"after {name} needs a {wanted} delivery")
            if name == "inspection_window":
                delivery["inspection_passed"] = True
            else:
                delivery["contest_passed"] = True
                # An expired Contestable delivery is Final without a transaction. 5.7
                delivery["status"] = "Final"
        else:
            raise Bad(f"unknown time move {name!r}; use one of {list(MOVES)}")
    for name in listed(at.get("before")):
        if name != "delivery_deadline":
            raise Bad(f"before supports only delivery_deadline, not {name!r}")
        if order["deadline_passed"]:
            raise Bad("before delivery_deadline, but the deadline has already passed")


def check_step(step):
    if not isinstance(step, dict):
        raise Bad("a step must be an object")
    extra = set(step) - STEP_KEYS
    if extra:
        raise Bad(f"unknown step keys {sorted(extra)}")
    if step.get("actor") not in MEMBERS:
        raise Bad(f"unknown actor {step.get('actor')!r}; use one of {sorted(MEMBERS)}")
    action = step.get("action")
    if action not in FUNCTIONS:
        raise Bad(f"unknown function {action!r}; it is not in contracts/org/src/lib.rs")
    if action not in MODELLED:
        raise Bad(f"{action} is not modelled by this checker")
    if not isinstance(step.get("args", {}), dict):
        raise Bad("args must be an object")
    error = step.get("expectError")
    if error is not None and error not in ERRORS:
        raise Bad(f"unknown error {error!r}; it is not in contracts/org/src/errors.rs")
    fails = step.get("transferFails", False)
    if fails is not True and fails is not False:
        raise Bad("transferFails must be true or false")
    if fails and error:
        raise Bad("transferFails and expectError cannot both be set")


def run_step(state, step):
    """Run one step. Returns the state to continue from."""
    check_step(step)
    args = step.get("args", {})
    if "at" in step:
        move_time(state, step["at"], args)
    before = copy.deepcopy(state)
    error, paid = None, 0
    try:
        paid = MODELLED[step["action"]](state, step["actor"], args)
    except Fail as e:
        error = str(e)
    expected = step.get("expectError")
    if step.get("transferFails"):
        if error:
            raise Bad(f"transferFails, but the call failed first with {error}")
        if paid <= 0:
            raise Bad("transferFails, but the call pays nothing, so no transfer can fail")
        return before  # the transfer fails, so the whole transaction reverts. 5.9
    if expected and error != expected:
        raise Bad(f"expected {expected}, got {error or 'success'}")
    if error and not expected:
        raise Bad(f"failed with {error}")
    return before if error else state


def check_accounting(state):
    """The equations in 5.4 must hold after every step."""
    orders = state["orders"]
    reserved = sum(o["total"] - o["paid"] for o in orders if o["status"] in ("Approved", "Active"))
    spent = sum(o["paid"] - o["refunded"] for o in orders)
    if state["allocated"] != state["available"] + state["reserved"] + state["spent"]:
        raise Bad("allocated != available + reserved + spent")
    if state["reserved"] != reserved:
        raise Bad(f"reserved {state['reserved']} != unpaid on open orders {reserved}")
    if state["spent"] != spent:
        raise Bad(f"spent {state['spent']} != paid minus refunded {spent}")
    if min(state["available"], state["reserved"], state["spent"]) < 0:
        raise Bad("a balance went below zero")


def compare(state, scenario):
    expect = scenario.get("expect", {})
    orders = state["orders"]
    if not orders:
        raise Bad("no order was submitted")
    got = {"available": state["available"], "reserved": state["reserved"],
           "spent": state["spent"], "orderStatus": orders[0]["status"]}
    for key, value in got.items():
        if expect.get(key) != value:
            raise Bad(f"{key}: expected {expect.get(key)}, got {value}")
    others = OTHER_ORDERS.get(scenario.get("id"), {})
    for number, status in others.items():
        if len(orders) < number:
            raise Bad(f"order {number} was never submitted")
        if orders[number - 1]["status"] != status:
            raise Bad(f"order {number}: expected {status}, got {orders[number - 1]['status']}")
    if len(orders) != 1 + len(others):
        raise Bad(f"{len(orders)} orders, but expect covers {1 + len(others)}")
    return ", ".join(f"{key} {value}" for key, value in got.items())


def replay(start, scenario, lenient):
    steps = scenario.get("steps")
    if not isinstance(steps, list):
        raise Bad("steps must be a list")
    if not steps:
        if lenient:
            return "skipped, no steps"
        raise Bad("no steps. Write them, or run with --lenient")
    state = new_state(start)
    for index, step in enumerate(steps):
        try:
            state = run_step(state, step)
            check_accounting(state)
        except Bad as e:
            label = f"{step.get('actor')} {step.get('action')}" if isinstance(step, dict) else "?"
            raise Bad(f"step {index} ({label}): {e}")
    return compare(state, scenario)


def main():
    lenient = "--lenient" in sys.argv
    if not FILE.exists():
        print(f"ERROR: {FILE} not found. Run this from the repo root", file=sys.stderr)
        return 1
    data = json.loads(FILE.read_text(encoding="utf-8"))
    start, scenarios = data.get("start", {}), data.get("scenarios", [])
    errors = []
    for key in ("allocated", "lines", "tiers"):
        if key not in start:
            errors.append(f"start.{key} is missing")
    if not scenarios:
        errors.append("no scenarios found")
    for scenario in (scenarios if not errors else []):
        sid = scenario.get("id", "?")
        try:
            print(f"{sid} ok: {replay(start, scenario, lenient)}")
        except Bad as e:
            errors.append(f"{sid}: {e}")
    for e in errors:
        print("ERROR:", e, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main())
