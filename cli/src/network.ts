import "dotenv/config";
import { Keypair, Networks, rpc } from "@stellar/stellar-sdk";

export type Network = "testnet" | "mainnet";

export interface NetworkConfig {
  rpcUrl: string;
  networkPassphrase: string;
  keypair: Keypair;
}

export function getNetworkConfig(network: Network): NetworkConfig {
  const rpcUrl =
    network === "mainnet"
      ? (process.env.MAINNET_RPC_URL ?? "https://soroban-rpc.stellar.org")
      : (process.env.TESTNET_RPC_URL ?? "https://soroban-testnet.stellar.org");

  const secretKey =
    network === "mainnet"
      ? process.env.MAINNET_SECRET_KEY
      : process.env.TESTNET_SECRET_KEY;

  if (!secretKey) {
    throw new Error(`Missing ${network.toUpperCase()}_SECRET_KEY in environment`);
  }

  return {
    rpcUrl,
    networkPassphrase: network === "mainnet" ? Networks.PUBLIC : Networks.TESTNET,
    keypair: Keypair.fromSecret(secretKey),
  };
}

export function getServer(config: NetworkConfig): rpc.Server {
  return new rpc.Server(config.rpcUrl, { allowHttp: false });
}
