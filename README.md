# LibreMed

### Universal Decentralized Healthcare Voucher Router

LibreMed turns slow government health financial aid vouchers into secure, instant, fraud-proof digital tokens on the Stellar network, saving unbanked patients from hours of bureaucratic waiting lines and ensuring local pharmacies get paid immediately.

---

## ❌ The Problem
A low-income patient in Manila diagnosed with a critical illness faces up to twelve hours of agonizing waiting lines at government offices to secure physical medical financial assistance vouchers, only for local pharmacies to reject those paper guarantees because traditional bureaucratic networks take three to six months to actually settle the cash payments.

## 💡 The Solution
LibreMed allows social workers to issue non-transferable digital healthcare subsidy vouchers straight to a patient's mobile wallet application, where a retail pharmacy clerk simply scans a checkout QR code to trigger a Soroban smart contract on Stellar that burns the one-time token and instantly deposits digital fiat currency directly into the store’s account.

---

## ⏱️ Hackathon Timeline Milestone
* **Phase 1:** Soroban Smart Contract Architecture and Asset Issuance Strategy (Complete)
* **Phase 2:** Integration with Account Abstraction Mobile Wallet Shell & QR Parsing Engine
* **Phase 3:** LGU / Pharmacy Terminal Front-end Integration Prototype Deployment

## 🚀 Stellar Features Used
* **Soroban Smart Contracts:** Securely logic-locks voucher lifecycles, identities, and conditions.
* **Asset/Token Subsystem:** Mints non-transferable token models representing specific medical authorizations.
* **Instant Stablecoin Settlements:** Employs Stellar rails to fulfill real-time settlement liquidity to merchant wallets.

## 🎯 Vision and Purpose
To break the cycle of systemic friction in public infrastructure finance distribution. LibreMed re-imagines medical subsidies not as slow paperwork loops, but as programmatic financial utility streams that establish structural economic dignity for marginalized citizens.

---

## 🧰 Prerequisites
* Rust Toolchain (`rustc 1.75.0` or later)
* WebAssembly Target Support: `rustup target add wasm32-unknown-unknown`
* Stellar CLI installed locally.

## 🏗️ Compilation & Local Validation

```bash
# Build the contract target artifact binaries
soroban contract build

# Execute the isolated 5-unit test verification harness
cargo test

📋 Contract ID: CAEPSMQHNSLZOBNNNVYUQRICCZNKDTKFC4IVUJF5KIFGPY6KTO3YSACG
Link : https://stellar.expert/explorer/testnet/contract/CAEPSMQHNSLZOBNNNVYUQRICCZNKDTKFC4IVUJF5KIFGPY6KTO3YSACG

![alt text](image.png)