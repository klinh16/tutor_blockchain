# Title
TutorEscrow – Secure Tutor Payment DApp (tutor-escrow-contract)

# Project Description
The private tutoring market often suffers from a major trust issue: tutors may complete teaching sessions but fail to receive payment due to delayed salaries, lack of commitment, or intentional non-payment from clients. On the other hand, parents may hesitate to pay upfront without guarantees regarding teaching quality or continuity.

This project was developed to address these concerns by introducing a decentralized escrow-based payment system on the Stellar blockchain network using Rust and the Soroban SDK.

Through smart contract automation, the system securely locks tutoring salaries in advance and only releases payments under predefined conditions. This mechanism protects tutors from salary fraud while ensuring fairness and transparency for both parties.

The platform is particularly suitable for tutoring services, freelance educational activities, or any long-term service agreement that requires installment-based payments with dispute protection.

# Core Features

## Secure Escrow Initialization
The contract securely stores tutoring payments in escrow immediately after a booking is created. Parents are required to deposit the total tuition amount upfront, preventing payment evasion after teaching has been completed.

## Multi-Booking Tutor Support
The system allows a single tutor to manage multiple tutoring contracts simultaneously, enabling scalability and flexibility for professional tutors handling several students.

## Monthly Salary Claim System (request_salary)
Tutors can request monthly salary payouts after completing each teaching period.

Instead of immediate automatic transfers, the request enters a temporary approval stage where the parent has the opportunity to either:

- Approve the payment
- Raise a dispute
- Ignore the request (leading to automatic payout after timeout)

## Automatic Timeout Protection (claim_timeout_payment)
To prevent tutors from being unfairly denied payment, the smart contract automatically releases salary after a predefined timeout period (e.g., 7 days) if the parent fails to respond.

This feature minimizes salary fraud and protects tutors against intentional payment avoidance.

## Mid-Contract Cancellation (cancel_booking)
Both tutors and parents are allowed to terminate a tutoring agreement before completion.

The contract automatically calculates remaining escrow funds:

- Approved months → transferred to tutor
- Unused months → refunded to parent

This ensures fair settlement without requiring intermediaries.

## Dispute Resolution Mechanism (raise_dispute)
If conflicts arise regarding a payment request, parents can temporarily freeze only the disputed monthly payout rather than locking the entire tutoring contract.

An authorized Admin account can later resolve the dispute by deciding:

- Tutor wins → monthly salary released
- Parent wins → disputed payment cancelled

This design maintains contract continuity while avoiding unnecessary service interruption.

## Strict Authentication
The contract leverages Soroban’s `require_auth()` mechanism to ensure that all state-changing actions are cryptographically verified by the legitimate wallet owner.

Sensitive operations such as:

- Creating bookings
- Accepting tutoring contracts
- Salary approval
- Dispute resolution
- Contract cancellation

all require secure wallet authorization.

# Contract Workflow

### 1. Booking Creation
A parent creates a tutoring booking by specifying:

- Tutor wallet address
- Monthly salary amount
- Total teaching duration (months)

The full tuition amount is deposited into the smart contract escrow.

### 2. Tutor Acceptance
The tutor accepts the tutoring contract.

Contract status changes:

```text
Pending → Active
```

### 3. Monthly Salary Request
After completing a teaching month, the tutor requests salary:

```text
Active → WaitingApproval
```

### 4. Parent Decision
The parent may:

- Approve payment → tutor receives XLM
- Raise dispute → payment frozen
- Ignore → tutor claims timeout payment after 7 days

### 5. Contract Completion or Cancellation
The contract ends either:

- Successfully after all months are paid
- Early cancellation with proportional refund

# Smart Contract Functions

### Initialization
```rust
initialize(admin)
```

### Booking Creation
```rust
create_booking()
```

### Tutor Acceptance
```rust
accept_booking()
```

### Monthly Salary Request
```rust
request_salary()
```

### Parent Payment Approval
```rust
approve_payment()
```

### Timeout Salary Claim
```rust
claim_timeout_payment()
```

### Raise Dispute
```rust
raise_dispute()
```

### Resolve Dispute
```rust
resolve_dispute()
```

### Cancel Booking
```rust
cancel_booking()
```

### Read Booking Information
```rust
get_booking()
```

# Technology Stack

- **Blockchain Network:** Stellar Testnet
- **Smart Contract Framework:** Soroban SDK
- **Programming Language:** Rust
- **Asset Used:** Native XLM
- **Development Environment:** VSCode + Cargo

# Contract Link
Contract on Stellar Expert (Testnet):
 https://stellar.expert/explorer/testnet/tx/1e0363d893a45ea42d150945636060f469eb285bb089af6dad0fb4426463c37f


# Interaction Screenshots
<img width="1920" height="1080" alt="image" src="https://github.com/user-attachments/assets/a0445392-c54f-4a3b-b4b1-6cecd6f2b1cc" />


### Booking Creation and Escrow Deposit
`screenshot_create_booking.png`

### Tutor Accept Booking
`screenshot_accept_booking.png`

### Monthly Salary Approval
`screenshot_salary_approval.png`

### Dispute Resolution
`screenshot_dispute.png`

### Contract Cancellation and Refund
`screenshot_cancel_refund.png`

# Future Scope

## Front-end Integration
Develop a web-based user interface using React.js and integrate it with the Stellar Freighter Wallet, allowing parents and tutors to interact with the smart contract without using terminal commands.

## Tutor Reputation System
Implement an on-chain rating and review system where both tutors and parents can evaluate each other after contract completion.

## Decentralized Arbitration
Replace the centralized Admin dispute resolution mechanism with decentralized voting or multi-signature governance for fairer conflict resolution.

## Session Verification Mechanism
Introduce OTP or QR-based attendance confirmation to verify actual tutoring sessions before salary requests are submitted.

## Multi-Currency Support
Expand beyond native XLM by supporting Soroban Token Interface assets such as USDC or custom educational tokens.

# Author Profile

**Full Name:** Trinh Khanh Linh 
**Role:** Student / Blockchain Developer  
**GitHub:** [(klinh16)](https://github.com/klinh16)
