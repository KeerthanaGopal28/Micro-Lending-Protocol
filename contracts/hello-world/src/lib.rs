#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, Symbol, symbol_short, String};

// Loan status tracking
#[contracttype]
#[derive(Clone, PartialEq)]
pub enum LoanStatus {
    Active,
    Repaid,
    Defaulted,
}

// Individual loan structure
#[contracttype]
#[derive(Clone)]
pub struct Loan {
    pub loan_id: u64,
    pub borrower: Address,
    pub lender: Address,
    pub amount: i128,
    pub interest_rate: u32,      // basis points (e.g., 500 = 5%)
    pub repayment_amount: i128,
    pub issued_at: u64,
    pub due_date: u64,
    pub status: LoanStatus,
}

// Platform statistics
#[contracttype]
#[derive(Clone)]
pub struct PlatformStats {
    pub total_loans: u64,
    pub active_loans: u64,
    pub total_volume: i128,
    pub repaid_loans: u64,
}

// Storage keys
const LOAN_COUNTER: Symbol = symbol_short!("LOAN_CNT");
const STATS: Symbol = symbol_short!("STATS");

#[contracttype]
pub enum LoanBook {
    Loan(u64),
}

#[contract]
pub struct MicroLendingContract;

#[contractimpl]
impl MicroLendingContract {
    
    /// Create a new loan request
    /// Lender instantly disburses funds to borrower
    pub fn create_loan(
        env: Env,
        lender: Address,
        borrower: Address,
        amount: i128,
        interest_rate: u32,
        duration_days: u64,
    ) -> u64 {
        // Verify lender authorization
        lender.require_auth();
        
        // Validate inputs
        if amount <= 0 {
            panic!("Loan amount must be positive");
        }
        if interest_rate > 10000 {
            panic!("Interest rate cannot exceed 100%");
        }
        
        // Generate unique loan ID
        let mut loan_counter: u64 = env.storage().instance().get(&LOAN_COUNTER).unwrap_or(0);
        loan_counter += 1;
        
        // Calculate repayment amount (principal + interest)
        let interest = (amount * interest_rate as i128) / 10000;
        let repayment_amount = amount + interest;
        
        // Get current timestamp and calculate due date
        let issued_at = env.ledger().timestamp();
        let due_date = issued_at + (duration_days * 86400); // 86400 seconds per day
        
        // Create loan record
        let loan = Loan {
            loan_id: loan_counter,
            borrower: borrower.clone(),
            lender: lender.clone(),
            amount,
            interest_rate,
            repayment_amount,
            issued_at,
            due_date,
            status: LoanStatus::Active,
        };
        
        // Update platform statistics
        let mut stats = Self::get_stats(env.clone());
        stats.total_loans += 1;
        stats.active_loans += 1;
        stats.total_volume += amount;
        
        // Store loan and stats
        env.storage().instance().set(&LoanBook::Loan(loan_counter), &loan);
        env.storage().instance().set(&STATS, &stats);
        env.storage().instance().set(&LOAN_COUNTER, &loan_counter);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Loan created - ID: {}, Amount: {}", loan_counter, amount);
        loan_counter
    }
    
    /// Repay an active loan
    pub fn repay_loan(env: Env, loan_id: u64, borrower: Address) {
        // Verify borrower authorization
        borrower.require_auth();
        
        // Get loan record
        let mut loan = Self::get_loan(env.clone(), loan_id);
        
        // Validate loan exists and is active
        if loan.loan_id == 0 {
            panic!("Loan not found");
        }
        if loan.status != LoanStatus::Active {
            panic!("Loan is not active");
        }
        if loan.borrower != borrower {
            panic!("Only borrower can repay this loan");
        }
        
        // Update loan status
        loan.status = LoanStatus::Repaid;
        
        // Update platform statistics
        let mut stats = Self::get_stats(env.clone());
        stats.active_loans -= 1;
        stats.repaid_loans += 1;
        
        // Store updated data
        env.storage().instance().set(&LoanBook::Loan(loan_id), &loan);
        env.storage().instance().set(&STATS, &stats);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Loan repaid - ID: {}, Amount: {}", loan_id, loan.repayment_amount);
    }
    
    /// Mark a loan as defaulted (can be called by lender after due date)
    pub fn mark_default(env: Env, loan_id: u64, lender: Address) {
        // Verify lender authorization
        lender.require_auth();
        
        // Get loan record
        let mut loan = Self::get_loan(env.clone(), loan_id);
        
        // Validate conditions
        if loan.loan_id == 0 {
            panic!("Loan not found");
        }
        if loan.status != LoanStatus::Active {
            panic!("Loan is not active");
        }
        if loan.lender != lender {
            panic!("Only lender can mark default");
        }
        
        let current_time = env.ledger().timestamp();
        if current_time < loan.due_date {
            panic!("Loan has not reached due date");
        }
        
        // Update loan status
        loan.status = LoanStatus::Defaulted;
        
        // Update statistics
        let mut stats = Self::get_stats(env.clone());
        stats.active_loans -= 1;
        
        // Store updated data
        env.storage().instance().set(&LoanBook::Loan(loan_id), &loan);
        env.storage().instance().set(&STATS, &stats);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Loan marked as defaulted - ID: {}", loan_id);
    }
    
    /// View loan details by ID
    pub fn get_loan(env: Env, loan_id: u64) -> Loan {
        env.storage()
            .instance()
            .get(&LoanBook::Loan(loan_id))
            .unwrap_or(Loan {
                loan_id: 0,
                borrower: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
                lender: Address::from_string(&String::from_str(&env, "GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF")),
                amount: 0,
                interest_rate: 0,
                repayment_amount: 0,
                issued_at: 0,
                due_date: 0,
                status: LoanStatus::Defaulted,
            })
    }
    
    /// View platform statistics
    pub fn get_stats(env: Env) -> PlatformStats {
        env.storage()
            .instance()
            .get(&STATS)
            .unwrap_or(PlatformStats {
                total_loans: 0,
                active_loans: 0,
                total_volume: 0,
                repaid_loans: 0,
            })
    }
}