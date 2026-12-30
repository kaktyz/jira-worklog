IMAGE  ?= jira-worklog
CSV    ?= worklog.csv
CONF   ?= $(HOME)/.jira-worklog.conf

.PHONY: help build run dry test install clean

help: ## Список команд
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F':.*## ' '{printf "  \033[1m%-10s\033[0m %s\n", $$1, $$2}'

build: ## Собрать docker-образ
	docker build -t $(IMAGE) .

run: ## Списать время (CSV и конфиг монтируются read-only)
	docker run --rm \
		-v $(CURDIR)/$(CSV):/data/worklog.csv:ro \
		-v $(CONF):/root/.jira-worklog.conf:ro \
		$(IMAGE)

dry: ## Dry-run: показать, что будет отправлено (без конфига)
	docker run --rm \
		-v $(CURDIR)/$(CSV):/data/worklog.csv:ro \
		$(IMAGE) --dry-run

test: ## Тесты парсинга (cargo test)
	cargo test

install: ## Собрать бинарник локально в ~/.local/bin
	cargo build --release
	install -Dm755 target/release/jira-worklog $(HOME)/.local/bin/jira-worklog

clean: ## Удалить бинарники и docker-образ
	cargo clean
	-docker rmi $(IMAGE)