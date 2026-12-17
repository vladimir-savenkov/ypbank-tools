# ypbank-tools

Один Cargo-пакет для чтения, записи, конвертации и сравнения банковских операций. Внешние зависимости не используются.

Состав пакета:

- библиотека `ypbank_tools` (`src/lib.rs`);
- приложение `converter` (`src/main.rs`);
- приложение `comparer` (`src/bin/comparer.rs`).

## Сборка и проверка

Нужен установленный Rust с Cargo.

```bash
cargo build
cargo fmt --check
cargo check
cargo test
```

## Модель данных

Все форматы преобразуются в `Transaction` с полями:

- `date` — календарная дата `YYYY-MM-DD`;
- `category` — непустая UTF-8 строка без управляющих символов и пробелов по краям;
- `kind` — `income` или `expense`;
- `amount` — неотрицательное целое число `u64`, например сумма в копейках.

Порядок транзакций сохраняется. Пробелы вокруг полей CSV и text при чтении удаляются. Пустые строки не игнорируются и считаются некорректными записями.

## Форматы

### CSV

Первая строка обязана быть точным заголовком `date,category,kind,amount`. Далее каждая непустая строка содержит четыре поля. Поддерживается LF и CRLF; кавычки и экранирование запятых не используются, поэтому категория в CSV не может содержать запятую.

```csv
date,category,kind,amount
2026-04-01,salary,income,120000
2026-04-02,rent,expense,40000
```

### Text

Одна строка — одна операция, поля разделяются точкой с запятой. Категория не может содержать `;`.

```text
2026-04-01;salary;income;120000
2026-04-02;rent;expense;40000
```

### Bin

Бинарный формат YPBK версии 1 детерминирован: одинаковый список транзакций всегда дает одинаковую последовательность байт. Многобайтовые числа записываются в little-endian. Выравнивания и padding нет.

Файл начинается с заголовка:

| Поле | Размер | Значение |
|---|---:|---|
| magic | 4 байта | ASCII `YPBK` |
| version | 1 байт | `1` |
| record_count | 4 байта | количество записей, `u32 LE` |

Далее идет ровно `record_count` записей:

| Поле | Размер | Значение |
|---|---:|---|
| date | 10 байт | ASCII-дата `YYYY-MM-DD` |
| category_len | 4 байта | длина категории в байтах, `u32 LE` |
| category | `category_len` байт | UTF-8 без завершающего нуля |
| kind | 1 байт | `0` — income, `1` — expense |
| amount | 8 байт | сумма, `u64 LE` |

Пустой список кодируется девятью байтами заголовка с нулевым числом записей. Неизвестная версия, неверная длина, обрезанные данные и любые байты после последней записи вызывают ошибку.

## converter

```bash
converter --from <csv|text|bin> --to <csv|text|bin> [ФАЙЛ|-]
```

Если файл не указан или равен `-`, вход читается из stdin. Результат всегда записывается в stdout. Также поддерживаются `-f`/`--input-format` и `-t`/`--output-format`.

Примеры:

```bash
cargo run --bin converter -- --from csv --to bin operations.csv > operations.bin
cargo run --bin converter -- --from bin --to text operations.bin
cat operations.csv | cargo run --bin converter -- --from csv --to text
```

При ошибке аргументов, чтения, парсинга или записи приложение печатает сообщение в stderr и возвращает код `2`.

## comparer

```bash
comparer --left-format <csv|text|bin> --right-format <csv|text|bin> ЛЕВЫЙ_ФАЙЛ ПРАВЫЙ_ФАЙЛ
```

Пример:

```bash
cargo run --bin comparer -- \
  --left-format csv --right-format bin operations.csv operations.bin
```

Сравнение выполняется после парсинга, по порядку записей. Сначала проверяется количество транзакций, затем поля `date`, `category`, `kind`, `amount` каждой пары. При расхождении выводится первое различие, например:

```text
Транзакции отличаются на позиции 3: amount: 6500 != 7000
```

Коды выхода:

- `0` — списки совпадают (также используется для `--help`);
- `1` — найдено различие;
- `2` — ошибка аргументов, открытия файла или парсинга.

## API библиотеки

- `read_transactions(reader, format)` читает любой `Read` в `Vec<Transaction>`;
- `write_transactions(writer, transactions, format)` пишет в любой `Write`;
- `convert(reader, writer, input_format, output_format)` выполняет конвертацию через общий `Vec<Transaction>`;
- `compare_transactions(left, right)` возвращает `None` или структурированное первое различие.

Ошибки представлены собственным `ypbank_tools::Error`, реализующим `Display` и `std::error::Error`.
