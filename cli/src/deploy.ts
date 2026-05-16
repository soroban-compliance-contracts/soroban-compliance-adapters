import {
  Address,
  Keypair,
  Operation,
  rpc,
  TransactionBuilder,
  xdr,
} from "@stellar/stellar-sdk";
import { NetworkConfig, getServer } from "./network.js";
import * as fs from "fs";

const BASE_FEE = "100";
const TIMEOUT = 30;

export async function uploadAndDeploy(
  wasmPath: string,
  config: NetworkConfig
): Promise<string> {
  const server = getServer(config);
  const wasmBytes = fs.readFileSync(wasmPath);

  // 1. Upload (install) WASM
  const account = await server.getAccount(config.keypair.publicKey());
  const uploadTx = new TransactionBuilder(account, {
    fee: BASE_FEE,
    networkPassphrase: config.networkPassphrase,
  })
    .addOperation(Operation.uploadContractWasm({ wasm: wasmBytes }))
    .setTimeout(TIMEOUT)
    .build();

  const preparedUpload = await server.prepareTransaction(uploadTx);
  preparedUpload.sign(config.keypair);
  const uploadSend = await server.sendTransaction(preparedUpload);
  const uploadResult = await waitForSuccess(server, uploadSend.hash);

  // Extract wasm hash from the return value (ScBytes)
  const wasmHash = uploadResult.returnValue!.bytes();

  // 2. Deploy contract instance
  const account2 = await server.getAccount(config.keypair.publicKey());
  const salt = crypto.getRandomValues(new Uint8Array(32));
  const deployTx = new TransactionBuilder(account2, {
    fee: BASE_FEE,
    networkPassphrase: config.networkPassphrase,
  })
    .addOperation(
      Operation.createCustomContract({
        wasmHash: Buffer.from(wasmHash),
        address: Address.fromString(config.keypair.publicKey()),
        salt: Buffer.from(salt),
      })
    )
    .setTimeout(TIMEOUT)
    .build();

  const preparedDeploy = await server.prepareTransaction(deployTx);
  preparedDeploy.sign(config.keypair);
  const deploySend = await server.sendTransaction(preparedDeploy);
  const deployResult = await waitForSuccess(server, deploySend.hash);

  // Return value is the contract address as ScAddress
  const contractAddress = Address.fromScVal(deployResult.returnValue!);
  return contractAddress.toString();
}

async function waitForSuccess(
  server: rpc.Server,
  hash: string
): Promise<rpc.Api.GetSuccessfulTransactionResponse> {
  for (let i = 0; i < 20; i++) {
    await new Promise((r) => setTimeout(r, 1500));
    const status = await server.getTransaction(hash);
    if (status.status === rpc.Api.GetTransactionStatus.SUCCESS) {
      return status as rpc.Api.GetSuccessfulTransactionResponse;
    }
    if (status.status === rpc.Api.GetTransactionStatus.FAILED) {
      throw new Error(`Transaction ${hash} failed`);
    }
  }
  throw new Error(`Transaction ${hash} timed out`);
}
