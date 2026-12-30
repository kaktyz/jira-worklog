# jira-worklog — списание времени в Jira из CSV (Rust)

CLI для списания времени (worklogs) в Jira Server/DC из CSV-файла.
Локальная сборка: `cargo build --release` (бинарник можно положить в `~/.local/bin`).
Готовый контейнер — см. раздел 4.

## 1. Настройка (один раз)

Создай файл `~/.jira-worklog.conf`:

```
JIRA_URL=https://jira.твоя-компания.ru
JIRA_PAT=***
```

```bash
chmod 600 ~/.jira-worklog.conf
```

PAT создаётся в Jira: аватар → Profile → Personal Access Tokens → Create a token.
Токену нужны права на работу со временим (Work Logs) — обычно наследуются от твоих прав.

## 2. Файл со списанием

Редактируешь `worklog.csv` (разделитель — запятая, описания с запятыми
брай в двойные кавычки):

```csv
issue,time,description,date
PROJ-123,2h 30m,Доработал экспорт отчётов,
PROJ-456,45m,Созвон по требованиям,
PROJ-789,8,Тестирование релиза,2026-12-29
```

- `time` — `2h`, `30m`, `2h 30m`, `1д 2ч`, `30 мин`, `0.5h`; голое число = часы
- `date` — необязательно, по умолчанию сегодня

## 3. Запуск

```bash
jira-worklog worklog.csv --dry-run   # сначала проверь, что всё верно
jira-worklog worklog.csv             # списать время
```

Скрипт показывает OK/FAIL по каждой строке и выходит с кодом 1, если были ошибки.

## 4. Docker (без зависимости от окружения)

Через `make` (удобно — все команды в одном месте, `make help` покажет список):

```bash
make build   # собрать образ
make dry     # dry-run на worklog.csv
make run     # списать время (монтирует worklog.csv и ~/.jira-worklog.conf)
```

Без make — вручную:

Сборка:

```bash
docker build -t jira-worklog .
```

Списывание времени (CSV и конфиг монтируются read-only):

```bash
docker run --rm \
  -v ~/jira-worklog/worklog.csv:/data/worklog.csv:ro \
  -v ~/.jira-worklog.conf:/root/.jira-worklog.conf:ro \
  jira-worklog
```

Без аргументов контейнер берёт `/data/worklog.csv`. Опции — как обычно:

```bash
docker run --rm -v ~/jira-worklog/worklog.csv:/data/worklog.csv:ro jira-worklog --dry-run
docker run --rm -v ~/jira-worklog/worklog.csv:/data/worklog.csv:ro -v ~/.jira-worklog.conf:/root/.jira-worklog.conf:ro jira-worklog --dry-run
```

Вместо конфига можно передать credentials переменными окружения:

```bash
docker run --rm -e JIRA_URL -e JIRA_PAT \
  -v ~/jira-worklog/worklog.csv:/data/worklog.csv:ro \
  jira-worklog
```

Опубликовать образ:

```bash
docker tag jira-worklog <DOCKERHUB_USER>/jira-worklog:latest
docker push <DOCKERHUB_USER>/jira-worklog:latest
# на другом устройстве:
docker pull <DOCKERHUB_USER>/jira-worklog:latest
```