# soroban-compliance-adapters

Plug-and-play adapters connecting [soroban-compliance-primitives](../soroban-compliance-primitives) to KYC providers, SEP-8, and real-world regulated asset workflows.

## Project layout

```
adapters/          Rust — Smile Identity & Quadrata KYC oracle adapters
sep8/              Rust — SEP-8 regulated asset approval contract
examples/
  stablecoin/      Rust — allowlist-gated token
  security-token/  Rust — allowlist + KYC-gated token
cli/               TypeScript — deployment & management CLI
```

## Prerequisites

- Rust + `wasm32-unknown-unknown` target: `rustup target add wasm32-unknown-unknown`
- [Stellar CLI](https://developers.stellar.org/docs/tools/developer-tools/cli/install-cli) (optional, for manual inspection)
- Node.js ≥ 20

## Quickstart: deploy a compliant token end to end

### 1. Configure environment

```bash
cp .env.example .env
# Fill in TESTNET_SECRET_KEY and TESTNET_ADMIN with your testnet keypair.
# Fund the account at https://laboratory.stellar.org/#account-creator?network=test
```

### 2. Build everything

```bash
make build-all
```

### 3. Deploy a KYC adapter (Smile Identity)

```bash
node cli/dist/index.js --network testnet deploy-stablecoin \
  --admin GADMIN... \
  --token CTOKEN...
# Prints: contract: C<stablecoin-id>
```

### 4. Deploy the security token

```bash
node cli/dist/index.js --network testnet deploy-security-token \
  --admin GADMIN... \
  --token CTOKEN... \
  --kyc CKYC...
# Prints: contract: C<security-token-id>
```

### 5. Allowlist participants

```bash
node cli/dist/index.js --network testnet add-to-allowlist \
  --contract C<security-token-id> \
  --address GALICE...

node cli/dist/index.js --network testnet add-to-allowlist \
  --contract C<security-token-id> \
  --address GBOB...
```

### 6. Check a KYC attestation

```bash
node cli/dist/index.js --network testnet check-attestation \
  --contract C<kyc-adapter-id> \
  --address GALICE...
```

### 7. Block an address

```bash
node cli/dist/index.js --network testnet block-address \
  --contract C<security-token-id> \
  --address GBAD...
```

Use `--json` on any command for machine-readable output.

## Architecture

### KYC adapters (oracle pattern)

Both `SmileIdentityAdapter` and `QuadrataAdapter` follow the same pattern:

1. `request_attestation(subject)` — emits a `KYC_REQ` event; an off-chain relayer picks this up and calls the provider API.
2. The relayer calls `fulfill(relayer, subject, ...)` with the result, writing an `Attestation` record on-chain.
3. Any contract can call `get_attestation(subject)` to read the current status.

### SEP-8 adapter

`Sep8Adapter.approve(sender, receiver)` checks both parties against the allowlist and the registered KYC adapter before returning `Success`, `Rejected(reason)`, or `Revised`.

### Example tokens

| Contract | Allowlist | KYC |
|---|---|---|
| `stablecoin` | ✓ | — |
| `security-token` | ✓ | ✓ |

## Make targets

| Target | Description |
|---|---|
| `build-all` | Compile all Rust contracts to WASM + build CLI |
| `test-all` | Run all Rust unit tests |
| `deploy-examples-testnet` | Deploy both example contracts to testnet |
