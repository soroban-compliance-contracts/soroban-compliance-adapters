#!/usr/bin/env node
import "dotenv/config";
import { Command } from "commander";
import { Address, nativeToScVal } from "@stellar/stellar-sdk";
import { getNetworkConfig, Network } from "./network.js";
import { uploadAndDeploy } from "./deploy.js";
import { invokeContract } from "./invoke.js";
import { output } from "./output.js";
import * as path from "path";
import { fileURLToPath } from "url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const WASM_DIR = path.resolve(
  __dirname,
  "../../target/wasm32-unknown-unknown/release"
);

const program = new Command();

program
  .name("compliance")
  .description("Manage soroban-compliance-adapters contracts")
  .version("0.1.0")
  .option("--json", "Output as JSON")
  .option("-n, --network <network>", "testnet or mainnet", "testnet");

// ── deploy-stablecoin ────────────────────────────────────────────────────────
program
  .command("deploy-stablecoin")
  .description("Deploy the stablecoin example contract")
  .requiredOption("--admin <address>", "Admin Stellar address")
  .requiredOption("--token <address>", "Underlying SAC token address")
  .action(async (opts) => {
    const json = program.opts().json as boolean;
    const config = getNetworkConfig(program.opts().network as Network);
    const contractId = await uploadAndDeploy(
      path.join(WASM_DIR, "example_stablecoin.wasm"), // cargo name: example-stablecoin
      config
    );
    await invokeContract(
      contractId,
      "initialize",
      [
        nativeToScVal(Address.fromString(opts.admin), { type: "address" }),
        nativeToScVal(Address.fromString(opts.token), { type: "address" }),
      ],
      config
    );
    output({ contract: contractId, network: program.opts().network }, json);
  });

// ── deploy-security-token ────────────────────────────────────────────────────
program
  .command("deploy-security-token")
  .description("Deploy the security token example contract")
  .requiredOption("--admin <address>", "Admin Stellar address")
  .requiredOption("--token <address>", "Underlying SAC token address")
  .requiredOption("--kyc <address>", "KYC adapter contract address")
  .action(async (opts) => {
    const json = program.opts().json as boolean;
    const config = getNetworkConfig(program.opts().network as Network);
    const contractId = await uploadAndDeploy(
      path.join(WASM_DIR, "example_security_token.wasm"),
      config
    );
    await invokeContract(
      contractId,
      "initialize",
      [
        nativeToScVal(Address.fromString(opts.admin), { type: "address" }),
        nativeToScVal(Address.fromString(opts.token), { type: "address" }),
        nativeToScVal(Address.fromString(opts.kyc), { type: "address" }),
      ],
      config
    );
    output({ contract: contractId, network: program.opts().network }, json);
  });

// ── add-to-allowlist ─────────────────────────────────────────────────────────
program
  .command("add-to-allowlist")
  .description("Add an address to a contract's allowlist")
  .requiredOption("--contract <id>", "Contract ID")
  .requiredOption("--address <addr>", "Address to allowlist")
  .action(async (opts) => {
    const json = program.opts().json as boolean;
    const config = getNetworkConfig(program.opts().network as Network);
    await invokeContract(
      opts.contract,
      "add_to_allowlist",
      [
        nativeToScVal(Address.fromString(config.keypair.publicKey()), { type: "address" }),
        nativeToScVal(Address.fromString(opts.address), { type: "address" }),
      ],
      config
    );
    output({ added: opts.address, contract: opts.contract }, json);
  });

// ── block-address ────────────────────────────────────────────────────────────
program
  .command("block-address")
  .description("Remove an address from a contract's allowlist")
  .requiredOption("--contract <id>", "Contract ID")
  .requiredOption("--address <addr>", "Address to block")
  .action(async (opts) => {
    const json = program.opts().json as boolean;
    const config = getNetworkConfig(program.opts().network as Network);
    await invokeContract(
      opts.contract,
      "remove_from_allowlist",
      [
        nativeToScVal(Address.fromString(config.keypair.publicKey()), { type: "address" }),
        nativeToScVal(Address.fromString(opts.address), { type: "address" }),
      ],
      config
    );
    output({ blocked: opts.address, contract: opts.contract }, json);
  });

// ── check-attestation ────────────────────────────────────────────────────────
program
  .command("check-attestation")
  .description("Query the KYC attestation for an address")
  .requiredOption("--contract <id>", "KYC adapter contract ID")
  .requiredOption("--address <addr>", "Address to check")
  .action(async (opts) => {
    const json = program.opts().json as boolean;
    const config = getNetworkConfig(program.opts().network as Network);
    const result = await invokeContract(
      opts.contract,
      "get_attestation",
      [nativeToScVal(Address.fromString(opts.address), { type: "address" })],
      config
    );
    output(result as object, json);
  });

program.parseAsync(process.argv).catch((err) => {
  console.error(err instanceof Error ? err.message : err);
  process.exit(1);
});
