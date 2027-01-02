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
    /// The caller does not hold the role, or is not the party, this needs.
    NotAuthorized = 1,
    /// Two parties of one order would be the same person, or a member.
    RoleConflict = 2,
    /// The change would leave the organization with no Admin.
    LastAdmin = 3,
    /// A role bit that does not exist.
    InvalidRoles = 4,
    /// The contract has no configuration. Cannot happen after deployment.
    NotInitialized = 5,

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
}
