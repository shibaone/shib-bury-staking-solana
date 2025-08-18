# Shib Bury Staking - Solana Implementation

This repository contains the Solana implementation of the vote escrowed style staking contracts originally developed for EVM chains. The contracts have been converted from Solidity to Rust using the Anchor framework.

## Overview

The Solana implementation provides the same vote escrowed staking functionality as the original EVM contracts but adapted for the Solana blockchain ecosystem. Users can stake tokens (both SPL tokens and native SOL) to receive voting power that decays linearly over time.

## Architecture

### Programs

1. **VotingEscrowed** (`voting_escrowed_staking`) - Main staking program for SPL tokens
2. **VotingEscrowedNative** (`voting_escrowed_native`) - Staking program for native SOL
3. **CrosschainHandler** (planned) - Handles cross-chain messaging and synchronization

### Key Differences from EVM Implementation

#### Solana-Specific Adaptations

1. **Account Model**: Instead of mappings, uses Program Derived Addresses (PDAs) to store state
2. **Token Handling**: Uses SPL Token program for token transfers instead of direct ERC20 calls
3. **Native SOL Support**: Separate program for native SOL staking using system program transfers
4. **Cross-Program Invocation**: Uses Anchor's CPI framework for inter-program communication
5. **Account Rent**: All accounts must maintain minimum rent balance

#### State Management

- **Global State**: Stored in singleton PDA accounts
- **User Locks**: Individual PDA for each user's staking position
- **Checkpoints**: Separate PDAs for user and global voting power history
- **Delegation**: Separate accounts for vote delegation records

#### Security Model

- **Signer Verification**: Uses Anchor's account constraints for authorization
- **PDA Seeds**: Deterministic account derivation prevents unauthorized access
- **Account Validation**: Comprehensive account validation through Anchor macros

## Contract Structure

### VotingEscrowed (SPL Token Staking)

```
programs/voting_escrowed_staking/
├── src/
│   ├── lib.rs                 # Main program entry point
│   ├── state.rs               # Account structures and events
│   ├── errors.rs              # Custom error definitions
│   ├── constants.rs           # Program constants and seeds
│   └── instructions/
│       ├── mod.rs             # Instruction module exports
│       ├── initialize.rs      # Initialize staking program
│       ├── create_lock.rs     # Create new staking lock
│       ├── increase_amount.rs # Increase stake amount
│       ├── increase_unlock_time.rs # Extend lock duration
│       ├── withdraw.rs        # Withdraw expired stakes
│       ├── early_withdraw.rs  # Early withdrawal with penalty
│       ├── checkpoint.rs      # Manual checkpointing
│       ├── delegate_votes.rs  # Vote delegation
│       ├── admin.rs           # Admin functions
│       └── crosschain.rs      # Cross-chain message handling
```

### VotingEscrowedNative (Native SOL Staking)

```
programs/voting_escrowed_native/
├── src/
│   ├── lib.rs                 # Main program entry point (native SOL)
│   ├── state.rs               # Native-specific account structures
│   ├── errors.rs              # Error definitions
│   ├── constants.rs           # Native-specific constants
│   └── instructions/          # Native SOL instruction handlers
```

## Key Features

### Vote Escrowed Mechanics

- **Time-Weighted Voting**: Voting power decreases linearly over lock duration
- **Maximum Lock Time**: 4 years maximum lock duration
- **Lock Extensions**: Users can extend lock time or increase stake amount
- **Early Withdrawal**: Configurable penalty for early withdrawal (default 30%)

### Cross-Chain Functionality

- **Multi-Chain Support**: Designed to work across multiple blockchain networks
- **Message Passing**: Cross-chain state synchronization (implementation pending)
- **Chain-Specific Tokens**: Each chain maintains its own token mappings

### Governance Integration

- **Vote Delegation**: Users can delegate voting power to other addresses
- **Historical Snapshots**: Point-in-time voting power queries
- **Checkpoint System**: Efficient historical state tracking

## Installation & Setup

### Prerequisites

- Rust 1.70+
- Solana CLI 1.16+
- Anchor 0.29+
- Node.js 18+

### Development Setup

1. Clone the repository:
```bash
cd shib-bury-staking-solana/voting_escrowed_staking
```

2. Install dependencies:
```bash
yarn install
```

3. Build the programs:
```bash
anchor build
```

4. Run tests:
```bash
anchor test
```

## Usage Examples

### Initialize Staking Program

```typescript
await program.methods
  .initialize(
    chainId,
    supportedChains,
    duration,
    earlyWithdrawalPenalty
  )
  .accounts({
    authority: provider.wallet.publicKey,
    votingEscrowed,
    tokenMint,
    // ... other accounts
  })
  .rpc();
```

### Create Lock

```typescript
await program.methods
  .createLock(
    amount,
    lockDuration,
    crosschainFees
  )
  .accounts({
    user: provider.wallet.publicKey,
    votingEscrowed,
    userTokenAccount,
    vaultTokenAccount,
    userLock,
    userPoint,
    // ... other accounts
  })
  .rpc();
```

### Delegate Votes

```typescript
await program.methods
  .delegateVotes(delegatePublicKey)
  .accounts({
    user: provider.wallet.publicKey,
    votingEscrowed,
    delegateRecord,
    newDelegateCheckpoint,
    // ... other accounts
  })
  .rpc();
```

## Account Structures

### VotingEscrowedState
- Main program configuration and global state
- Tracks total supply, epoch, and admin settings

### UserLock
- Individual user staking positions
- Contains amount, end time, and chain information

### UserPoint / GlobalPoint
- Historical voting power checkpoints
- Enables efficient point-in-time queries

### DelegateRecord / DelegateCheckpoint
- Vote delegation tracking
- Maintains delegation history for governance

## Security Considerations

### Anchor Security Features
- Automatic account validation
- Constraint-based authorization
- CPI safety checks

### Custom Security Measures
- Admin-only functions with proper access control
- Arithmetic overflow/underflow protection
- Reentrancy protection where applicable

### Audit Recommendations
- Comprehensive testing of edge cases
- Formal verification of vote counting logic
- Cross-chain message validation
- Economic security analysis

## Testing

The test suite covers:
- Basic staking operations (create, increase, withdraw)
- Vote delegation and checkpointing
- Early withdrawal penalties
- Administrative functions
- Cross-chain message handling
- Edge cases and error conditions

Run tests with:
```bash
anchor test
```

## Deployment

### Localnet
```bash
anchor localnet
```

### Devnet
```bash
anchor build
anchor deploy --provider.cluster devnet
```

### Mainnet
```bash
anchor build
anchor deploy --provider.cluster mainnet
```

## Migration from EVM

### Key Mapping Changes

| EVM Concept | Solana Equivalent |
|-------------|-------------------|
| Contract Storage | PDA Accounts |
| msg.sender | Signer Account |
| ERC20 Transfer | SPL Token CPI |
| ETH Transfer | System Program Transfer |
| Mappings | PDA with Seeds |
| Events | Anchor Events |
| Modifiers | Account Constraints |

### Preserved Functionality
- Same mathematical formulas for vote weight calculation
- Identical time-lock mechanics
- Compatible cross-chain message formats
- Equivalent admin functions

## Future Enhancements

1. **CrosschainHandler Program**: Complete implementation for cross-chain messaging
2. **Advanced Checkpointing**: Gas-optimized historical queries
3. **Liquid Staking**: Tradeable receipt tokens
4. **Governance Integration**: Direct proposal voting
5. **MEV Protection**: Front-running protection mechanisms

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes with tests
4. Submit a pull request

## License

This project is licensed under the MIT License - see the LICENSE file for details.

## Support

For questions and support:
- Create an issue in the repository
- Contact the development team
- Check the documentation in `/docs`

## Acknowledgments

- Original EVM implementation team
- Anchor framework contributors
- Solana developer community
- Vote escrowed mechanics (inspired by Curve Finance)