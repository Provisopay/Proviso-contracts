//! Numbered errors. Never reuse or renumber one after C-03.
//!
//! 1-19 roles, 20-39 input, 40-59 budgets and treasury,
//! 60-79 order state, 80-99 delivery and disputes.

use soroban_sdk::contracterror;

#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    // Roles
    NotAuthorized = 1,
    RoleConflict = 2,
    LastAdmin = 3,
    InvalidRoles = 4,

    // Input
    InvalidAmount = 20,
    InvalidLines = 21,
    InvalidTime = 22,
    InvalidTiers = 23,
    InvalidWindow = 24,
    InvalidAddress = 25,
    Overflow = 26,

    // Budgets and treasury
    BudgetNotFound = 40,
    BudgetInactive = 41,
    InsufficientBudget = 42,
    InsufficientUnallocated = 43,
    WithdrawalNotFound = 44,
    WithdrawalDone = 45,
    Frozen = 46,

    // Orders
    PoNotFound = 60,
    WrongPoStatus = 61,
    ApprovalExpired = 62,
    AlreadyApproved = 63,
    AboveTopTier = 64,
    DeadlinePassed = 65,
    DeadlineNotPassed = 66,
    RefundTooLarge = 67,

    // Delivery and disputes
    DeliveryNotFound = 80,
    WrongDeliveryStatus = 81,
    DeliveryUnresolved = 82,
    InvalidQuantities = 83,
    InspectionStillOpen = 84,
    ContestWindowClosed = 85,
    ArbiterMismatch = 86,

    /// Scaffold only. Remove before the interface is frozen in C-03.
    NotImplemented = 255,
}
