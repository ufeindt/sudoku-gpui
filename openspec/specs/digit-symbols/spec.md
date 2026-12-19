# digit-symbols Specification

## Purpose

Defines the single character used to show each digit on boards of every
supported size, and how typed characters are turned back into digits.

## Requirements

### Requirement: Symbols for boards up to 9×9
When the side length `n` is at most 9, digit `d` SHALL be shown as the
character for `d`, so the symbols are `1` to `n`.

#### Scenario: 6×6 board
- **WHEN** digits 1 and 6 on a 6×6 board are converted to symbols
- **THEN** the symbols are `1` and `6`

#### Scenario: 9×9 board
- **WHEN** digit 9 on a 9×9 board is converted to a symbol
- **THEN** the symbol is `9`

### Requirement: Symbols for boards larger than 9×9
When `n` is greater than 9, digit `d` SHALL be shown as the `d`-th symbol of
the sequence `0`–`9` then `A`–`Z`. Digit 1 SHALL be `0`, so a 16×16 board uses
hexadecimal `0`–`F` and a 36×36 board uses all 36 symbols.

#### Scenario: 12×12 board
- **WHEN** digits 1, 10, 11 and 12 on a 12×12 board are converted to symbols
- **THEN** the symbols are `0`, `9`, `A` and `B`

#### Scenario: 16×16 board is hexadecimal
- **WHEN** digits 1 and 16 on a 16×16 board are converted to symbols
- **THEN** the symbols are `0` and `F`

#### Scenario: 36×36 board
- **WHEN** digit 36 on a 36×36 board is converted to a symbol
- **THEN** the symbol is `Z`

### Requirement: Parsing symbols into digits
A character SHALL parse to the digit whose symbol it is for the given board
size. Letters SHALL be accepted in either case. A character that is not a
symbol for that board size SHALL be rejected with an error.

#### Scenario: Round trip
- **WHEN** every digit of a board of any supported size is converted to its
  symbol and parsed back
- **THEN** the result is the original digit

#### Scenario: Lowercase letter
- **WHEN** `f` is parsed for a 16×16 board
- **THEN** the result is digit 16

#### Scenario: Zero on a small board
- **WHEN** `0` is parsed for a 9×9 board
- **THEN** parsing fails with an error

#### Scenario: Symbol beyond the board size
- **WHEN** `G` is parsed for a 16×16 board, or `7` for a 6×6 board
- **THEN** parsing fails with an error

#### Scenario: Not a symbol at all
- **WHEN** `.` or a space is parsed for any board
- **THEN** parsing fails with an error
