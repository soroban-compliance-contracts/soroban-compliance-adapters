.PHONY: build-all test-all deploy-examples-testnet cli-build

WASM_TARGET := wasm32-unknown-unknown
RELEASE_DIR := target/$(WASM_TARGET)/release

build-all: cli-build
	cargo build --target $(WASM_TARGET) --release

test-all:
	cargo test

cli-build:
	cd cli && npm install && npm run build

# Requires TESTNET_SECRET_KEY, TESTNET_ADMIN, TESTNET_TOKEN_ADDRESS in .env
deploy-examples-testnet: build-all cli-build
	@echo "Deploying stablecoin to testnet..."
	node cli/dist/index.js --network testnet deploy-stablecoin \
		--admin $$TESTNET_ADMIN \
		--token $$TESTNET_TOKEN_ADDRESS
	@echo "Deploying security-token to testnet..."
	node cli/dist/index.js --network testnet deploy-security-token \
		--admin $$TESTNET_ADMIN \
		--token $$TESTNET_TOKEN_ADDRESS \
		--kyc $$TESTNET_KYC_CONTRACT
