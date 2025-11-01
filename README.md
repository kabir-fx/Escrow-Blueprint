# Solana Escrow Blueprint

A secure, trustless token-to-token escrow system built on Solana using the Anchor framework. This program enables users to create offers for token exchanges that are held in escrow until another user accepts the offer, ensuring atomic and secure trades without requiring intermediaries.

## 🚀 Features

- **Secure Escrow System**: Tokens are locked in program-derived vaults until offers are fulfilled
- **Token-to-Token Exchanges**: Exchange any SPL token for any other SPL token
- **Program-Derived Addresses (PDAs)**: All escrow accounts use PDAs for enhanced security
- **Token Extensions Support**: Compatible with both classic SPL Token Program and Token Extensions Program
- **Atomic Transactions**: All exchanges happen atomically or not at all
- **Refund Mechanism**: Makers can refund their tokens if offers remain unaccepted
- **Comprehensive Testing**: Full test suite with edge cases and error scenarios

## 🏗️ Architecture

### Core Components

1. **Offer Account (PDA)**: Stores offer details including maker, token mints, amounts, and bump seed
2. **Escrow Vault (ATA)**: Token account owned by the offer PDA that holds escrowed tokens
3. **Three Main Instructions**:
   - `make_offer`: Create a new escrow offer
   - `take_offer`: Accept an existing offer
   - `refund_offer`: Refund tokens from unaccepted offers

### Security Features

- **PDA-based Ownership**: All critical accounts are owned by program PDAs
- **Authority Validation**: Only original makers can refund their offers
- **Atomic Operations**: Transfers and account closures happen in single transactions
- **Input Validation**: Comprehensive validation of amounts and token mints

## 📋 Prerequisites

- [Rust](https://rustup.rs/) (version 1.89.0)
- [Anchor](https://www.anchor-lang.com/) (version 0.31.1)
- [Node.js](https://nodejs.org/) (version 18+)
- [Yarn](https://yarnpkg.com/) or [npm](https://www.npmjs.com/)
- [Solana CLI](https://docs.solana.com/cli/install-solana-cli-tools)

## 🛠️ Installation & Setup

### 1. Clone the Repository

```bash
git clone https://github.com/kabir-fx/Escrow-Blueprint.git
cd Escrow-Blueprint
```

### 2. Install Dependencies

```bash
npm install
```

### 3. Build the Program

```bash
anchor build
```

### 4. Run Tests

```bash
anchor test
```

![Test Banner](./assets/tests.png)

## 🔧 Project Structure

```
├── programs/escrow/           # Anchor program source
│   ├── src/
│   │   ├── lib.rs            # Main program entry
│   │   ├── error.rs          # Error definitions
│   │   ├── state/            # Account structs
│   │   └── handlers/         # Instruction handlers
│   └── Cargo.toml            # Program dependencies
├── tests/                    # Test suite
├── dist/js-client/           # Generated TypeScript client
├── migrations/               # Deployment scripts
└── Anchor.toml               # Anchor configuration
```

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Add tests for new functionality
5. Ensure all tests pass
6. Submit a pull request

## 🔗 Related Links

- [Anchor Framework](https://www.anchor-lang.com/)
- [Solana Documentation](https://docs.solana.com/)
- [SPL Token Program](https://spl.solana.com/token)
- [Token Extensions Program](https://github.com/solana-program/token-extensions)
