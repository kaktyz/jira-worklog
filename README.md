# jira-worklog — списание времени в Jira из CSV (Rust)

Бинарник установлен в `~/.local/bin/jira-worklog`. Исходники: `~/jira-worklog/` (пересборка: `cargo build --release`).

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
python3 jira_worklog.py worklog.csv --dry-run   # сначала проверь, что всё верно
python3 jira_worklog.py worklog.csv             # списать время
```

Скрипт показывает OK/FAIL по каждой строке и выходит с кодом 1, если были ошибки.