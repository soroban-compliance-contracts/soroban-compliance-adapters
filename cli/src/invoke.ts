import {
  Contract,
  rpc,
  scValToNative,
  TransactionBuilder,
  xdr,
} from "@stellar/stellar-sdk";
import { NetworkConfig, getServer } from "./network.js";

const BASE_FEE = "100";
const TIMEOUT = 30;

export async function invokeContract(
  contractId: string,
  method: string,
  args: xdr.ScVal[],
  config: NetworkConfig
): Promise<unknown> {
  const server = getServer(config);
  const account = await server.getAccount(config.keypair.publicKey());
  const contract = new Contract(contractId);

  const tx = new TransactionBuilder(account, {
    fee: BASE_FEE,
    networkPassphrase: config.networkPassphrase,
  })
    .addOperation(contract.call(method, ...args))
    .setTimeout(TIMEOUT)
    .build();

  const prepared = await server.prepareTransaction(tx);
  prepared.sign(config.keypair);
  const send = await server.sendTransaction(prepared);

  for (let i = 0; i < 20; i++) {
    await new Promise((r) => setTimeout(r, 1500));
    const status = await server.getTransaction(send.hash);
    if (status.status === rpc.Api.GetTransactionStatus.SUCCESS) {
      const ok = status as rpc.Api.GetSuccessfulTransactionResponse;
      return ok.returnValue ? scValToNative(ok.returnValue) : null;
    }
    if (status.status === rpc.Api.GetTransactionStatus.FAILED) {
      throw new Error(`Transaction failed: ${send.hash}`);
    }
  }
  throw new Error("Transaction timed out");
}
