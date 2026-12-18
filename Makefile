# Gates locais do commons AUY. Nenhum segredo neste arquivo.
CARGO ?= cargo
SCANNER_IMAGE ?= pbsoft/sonar-scanner-cli:latest

.PHONY: check fmt clippy test golden deny typos length reports clippy-report coverage sonar check-all help

help: ## Lista os alvos
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | sed 's/:.*## /\t/'

check: ## Gates locais completos (delega ao gate único)
	./tools/verify.sh

fmt: ## Verifica a formatação
	CARGO="$(CARGO)" tools/check_fmt.sh

clippy: ## Lints com todas as features e sem default
	$(CARGO) clippy --workspace --all-targets --all-features --locked -- -D warnings
	$(CARGO) clippy --workspace --all-targets --no-default-features --locked -- -D warnings

test: ## Testes com todas as features e sem default
	$(CARGO) test --workspace --all-features --locked
	$(CARGO) test --workspace --no-default-features --locked

golden: ## Verifica o golden dev-only (use tools/golden.sh --bless para regenerar)
	tools/golden.sh

deny: ## Política de dependências
	cargo deny check

typos: ## Ortografia do corpus
	typos

length: ## Limite de 300 linhas por arquivo
	tools/check_file_length.sh crates

reports: clippy-report coverage ## Relatórios que o Sonar importa

clippy-report: ## Gera clippy-report.json
	$(CARGO) clippy --workspace --all-targets --all-features --message-format=json > clippy-report.json

coverage: ## Gera coverage.lcov
	$(CARGO) llvm-cov --workspace --all-features --lcov --output-path coverage.lcov

sonar: reports ## Envia ao servidor (exige SONAR_HOST_URL e SONAR_TOKEN)
	@test -n "$$SONAR_HOST_URL" || { echo "defina SONAR_HOST_URL" >&2; exit 2; }
	@test -n "$$SONAR_TOKEN" || { echo "defina SONAR_TOKEN" >&2; exit 2; }
	docker run --rm -e SONAR_HOST_URL -e SONAR_TOKEN -v "$$PWD:$$PWD" -w "$$PWD" $(SCANNER_IMAGE)

check-all: check sonar ## Tudo, incluindo a análise Sonar
