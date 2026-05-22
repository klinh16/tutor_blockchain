#![no_std]

use soroban_sdk::{
    contract, contractimpl, contracttype,
    token, Address, Env, Symbol,
};

const TIMEOUT_SECONDS: u64 = 7 * 24 * 60 * 60;

#[derive(Clone)]
#[contracttype]
pub enum BookingStatus {
    Pending,
    Active,
    WaitingApproval,
    Disputed,
    Cancelled,
    Completed,
}

#[derive(Clone)]
#[contracttype]
pub struct Booking {
    pub id: u64,
    pub parent: Address,
    pub tutor: Address,

    pub monthly_salary: i128,
    pub total_months: u32,

    pub paid_months: u32,

    pub total_deposit: i128,
    pub remaining_balance: i128,

    pub status: BookingStatus,

    // tháng đang request
    pub current_requested_month: u32,

    // timestamp request salary
    pub request_timestamp: u64,
}

#[derive(Clone)]
#[contracttype]
pub enum DataKey {
    Booking(u64),
    BookingCount,
    Admin,
}

#[contract]
pub struct TutorEscrowContract;

#[contractimpl]
impl TutorEscrowContract {

    // =========================
    // INIT ADMIN
    // =========================
    pub fn initialize(env: Env, admin: Address) {
        if env.storage().instance().has(&DataKey::Admin) {
            panic!("already initialized");
        }

        env.storage()
            .instance()
            .set(&DataKey::Admin, &admin);

        env.storage()
            .instance()
            .set(&DataKey::BookingCount, &0u64);
    }

    // =========================
    // CREATE BOOKING
    // =========================
    pub fn create_booking(
        env: Env,
        parent: Address,
        tutor: Address,
        monthly_salary: i128,
        total_months: u32,
        xlm_token: Address,
    ) -> u64 {
        parent.require_auth();

        if monthly_salary <= 0 {
            panic!("invalid salary");
        }

        if total_months == 0 {
            panic!("invalid months");
        }

        let mut count: u64 = env
            .storage()
            .instance()
            .get(&DataKey::BookingCount)
            .unwrap();

        count += 1;

        let total_deposit =
            monthly_salary * total_months as i128;

        // transfer XLM from parent -> contract
        let client = token::Client::new(
            &env,
            &xlm_token,
        );

        client.transfer(
            &parent,
            &env.current_contract_address(),
            &total_deposit,
        );

        let booking = Booking {
            id: count,
            parent,
            tutor,
            monthly_salary,
            total_months,
            paid_months: 0,
            total_deposit,
            remaining_balance: total_deposit,
            status: BookingStatus::Pending,
            current_requested_month: 0,
            request_timestamp: 0,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Booking(count), &booking);

        env.storage()
            .instance()
            .set(&DataKey::BookingCount, &count);

        count
    }

    // =========================
    // ACCEPT BOOKING
    // =========================
    pub fn accept_booking(
        env: Env,
        tutor: Address,
        booking_id: u64,
    ) {
        tutor.require_auth();

        let mut booking = Self::get_booking(
            env.clone(),
            booking_id,
        );

        if booking.tutor != tutor {
            panic!("not tutor");
        }

        match booking.status {
            BookingStatus::Pending => {}
            _ => panic!("invalid state"),
        }

        booking.status = BookingStatus::Active;

        env.storage()
            .persistent()
            .set(&DataKey::Booking(booking_id), &booking);
    }

    // =========================
    // REQUEST SALARY
    // =========================
    pub fn request_salary(
        env: Env,
        tutor: Address,
        booking_id: u64,
    ) {
        tutor.require_auth();

        let mut booking = Self::get_booking(
            env.clone(),
            booking_id,
        );

        if booking.tutor != tutor {
            panic!("not tutor");
        }

        match booking.status {
            BookingStatus::Active => {}
            _ => panic!("not active"),
        }

        if booking.paid_months >= booking.total_months {
            panic!("finished");
        }

        booking.status = BookingStatus::WaitingApproval;
        booking.current_requested_month =
            booking.paid_months + 1;

        booking.request_timestamp =
            env.ledger().timestamp();

        env.storage()
            .persistent()
            .set(&DataKey::Booking(booking_id), &booking);
    }

    // =========================
    // APPROVE PAYMENT
    // =========================
    pub fn approve_payment(
        env: Env,
        parent: Address,
        booking_id: u64,
        xlm_token: Address,
    ) {
        parent.require_auth();

        let mut booking = Self::get_booking(
            env.clone(),
            booking_id,
        );

        if booking.parent != parent {
            panic!("not parent");
        }

        match booking.status {
            BookingStatus::WaitingApproval => {}
            _ => panic!("invalid state"),
        }

        let client = token::Client::new(
            &env,
            &xlm_token,
        );

        client.transfer(
            &env.current_contract_address(),
            &booking.tutor,
            &booking.monthly_salary,
        );

        booking.paid_months += 1;
        booking.remaining_balance -=
            booking.monthly_salary;

        booking.current_requested_month = 0;
        booking.request_timestamp = 0;

        if booking.paid_months
            == booking.total_months
        {
            booking.status =
                BookingStatus::Completed;
        } else {
            booking.status =
                BookingStatus::Active;
        }

        env.storage()
            .persistent()
            .set(&DataKey::Booking(booking_id), &booking);
    }

    // =========================
    // TIMEOUT CLAIM
    // =========================
    pub fn claim_timeout_payment(
        env: Env,
        tutor: Address,
        booking_id: u64,
        xlm_token: Address,
    ) {
        tutor.require_auth();

        let mut booking = Self::get_booking(
            env.clone(),
            booking_id,
        );

        if booking.tutor != tutor {
            panic!("not tutor");
        }

        match booking.status {
            BookingStatus::WaitingApproval => {}
            _ => panic!("not waiting"),
        }

        let now = env.ledger().timestamp();

        if now
            < booking.request_timestamp
                + TIMEOUT_SECONDS
        {
            panic!("too early");
        }

        let client = token::Client::new(
            &env,
            &xlm_token,
        );

        client.transfer(
            &env.current_contract_address(),
            &booking.tutor,
            &booking.monthly_salary,
        );

        booking.paid_months += 1;
        booking.remaining_balance -=
            booking.monthly_salary;

        booking.current_requested_month = 0;
        booking.request_timestamp = 0;

        if booking.paid_months
            == booking.total_months
        {
            booking.status =
                BookingStatus::Completed;
        } else {
            booking.status =
                BookingStatus::Active;
        }

        env.storage()
            .persistent()
            .set(&DataKey::Booking(booking_id), &booking);
    }

    // =========================
    // RAISE DISPUTE
    // =========================
    pub fn raise_dispute(
        env: Env,
        parent: Address,
        booking_id: u64,
    ) {
        parent.require_auth();

        let mut booking = Self::get_booking(
            env.clone(),
            booking_id,
        );

        if booking.parent != parent {
            panic!("not parent");
        }

        match booking.status {
            BookingStatus::WaitingApproval => {}
            _ => panic!("cannot dispute"),
        }

        booking.status = BookingStatus::Disputed;

        env.storage()
            .persistent()
            .set(&DataKey::Booking(booking_id), &booking);
    }

    // =========================
    // RESOLVE DISPUTE
    // =========================
    pub fn resolve_dispute(
        env: Env,
        admin: Address,
        booking_id: u64,
        tutor_win: bool,
        xlm_token: Address,
    ) {
        admin.require_auth();

        let saved_admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .unwrap();

        if saved_admin != admin {
            panic!("not admin");
        }

        let mut booking = Self::get_booking(
            env.clone(),
            booking_id,
        );

        match booking.status {
            BookingStatus::Disputed => {}
            _ => panic!("not disputed"),
        }

        let client = token::Client::new(
            &env,
            &xlm_token,
        );

        if tutor_win {
            client.transfer(
                &env.current_contract_address(),
                &booking.tutor,
                &booking.monthly_salary,
            );

            booking.paid_months += 1;
            booking.remaining_balance -=
                booking.monthly_salary;
        }

        booking.current_requested_month = 0;
        booking.request_timestamp = 0;

        if booking.paid_months
            == booking.total_months
        {
            booking.status =
                BookingStatus::Completed;
        } else {
            booking.status =
                BookingStatus::Active;
        }

        env.storage()
            .persistent()
            .set(&DataKey::Booking(booking_id), &booking);
    }

    // =========================
    // CANCEL BOOKING
    // =========================
    pub fn cancel_booking(
        env: Env,
        caller: Address,
        booking_id: u64,
        xlm_token: Address,
    ) {
        caller.require_auth();

        let mut booking = Self::get_booking(
            env.clone(),
            booking_id,
        );

        let is_parent = booking.parent == caller;
        let is_tutor = booking.tutor == caller;

        if !is_parent && !is_tutor {
            panic!("unauthorized");
        }

        match booking.status {
            BookingStatus::Completed => {
                panic!("already completed")
            }
            BookingStatus::Cancelled => {
                panic!("already cancelled")
            }
            _ => {}
        }

        let refund_amount =
            booking.remaining_balance;

        let client = token::Client::new(
            &env,
            &xlm_token,
        );

        if refund_amount > 0 {
            client.transfer(
                &env.current_contract_address(),
                &booking.parent,
                &refund_amount,
            );
        }

        booking.remaining_balance = 0;
        booking.status =
            BookingStatus::Cancelled;

        env.storage()
            .persistent()
            .set(&DataKey::Booking(booking_id), &booking);
    }

    // =========================
    // GET BOOKING
    // =========================
    pub fn get_booking(
        env: Env,
        booking_id: u64,
    ) -> Booking {
        env.storage()
            .persistent()
            .get(&DataKey::Booking(
                booking_id,
            ))
            .unwrap()
    }
}
