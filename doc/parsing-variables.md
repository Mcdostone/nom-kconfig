# Parsing variables in Kconfig


**How the Kconfig parser from the kernel linux parse this input?**

```
module = MY_DRIVER

config $(module)_LOG_LEVEL_DBG
	bool "Debug"
	default y
```

The kernel replaces `$(module)` with its value **while reading words**, before the grammar sees the line. To the grammar, `config $(module)_DEBUG` and `config MY_DRIVER_DEBUG` are therefore identical.

This has three consequences:

- **A single pass.** The file is read from top to bottom, and a variable must be defined before it is used.
- **A variable yields a word, never syntax.** It cannot provide a keyword or an operator.
- **No trace in the result.** Variables are deleted at the end of parsing.

## Who does what

The preprocessor is not a preliminary step over the whole file: the lexer calls it each time it encounters a `$`.

```mermaid
flowchart LR
    F["Kconfig file<br/>raw text"] --> L["Lexer<br/>lexer.l"]
    L -->|tokens| G["Grammar<br/>parser.y"]
    G --> R["Result<br/>menu and symbol"]
    L -->|"word with $(...)"| P["Preprocessor<br/>preprocess.c"]
    P -->|expanded word| L
    G -->|"assignment: module = ..."| V["Variables<br/>variable_list"]
    V -->|value| P
```

1. **The grammar** requests tokens from the lexer one by one.
2. **The lexer** splits the text. If it sees a `$` in a word, it calls the preprocessor and returns the word already expanded.
3. **On an assignment**, the grammar stores the variable with `variable_add()`. The following lines can then use it.
4. **On an entry** such as `config`, it fills the final structures directly.

## A step-by-step example

```
module = MY_DRIVER

config $(module)_LOG_LEVEL_DBG
	bool "Debug"
	default y
```

### Line 1: the assignment

The lexer produces `T_WORD`, `T_EQUAL`, `T_ASSIGN_VAL`, `T_EOL`. The grammar calls `variable_add("module", "MY_DRIVER")`, which stores the text as is.

### Line 3: the config name

1. `config` gives the token `T_CONFIG`.
2. The lexer encounters `$` and calls `expand_token()`, which reads the rest of the line.
3. `expand_one_token()` replaces `$(module)` with `MY_DRIVER`, then continues up to the first character outside `A-Z a-z 0-9 _ -`. The suffix `_LOG_LEVEL_DBG` is therefore part of the same word.
4. The lexer returns a single token, and puts back into the stream whatever it read beyond it.

The grammar receives this:

```
T_CONFIG   T_WORD("MY_DRIVER_LOG_LEVEL_DBG")   T_EOL
T_BOOL     T_WORD_QUOTE("Debug")               T_EOL
T_DEFAULT  T_WORD("y")                         T_EOL
```

### The result

There is no AST describing the source text. The grammar creates a `struct menu` node, linked to a `struct symbol` (simplified view):

```
rootmenu
└── struct menu (Kconfig:3)
    ├── prompt → "Debug"
    └── sym → struct symbol
              ├── name = "MY_DRIVER_LOG_LEVEL_DBG"
              ├── type = S_BOOLEAN
              └── prop → P_PROMPT "Debug" → P_DEFAULT y
```

Neither `$(module)` nor the assignment appears in it. The generated `.config` contains `CONFIG_MY_DRIVER_LOG_LEVEL_DBG=y`.

## When the value is computed

The operator determines whether the value is computed at assignment or at each use.

| Operator | What is stored                               | When `$(...)` in the value is expanded                                |
| -------- | -------------------------------------------- | --------------------------------------------------------------------- |
| `=`      | the raw text                                 | at each use                                                           |
| `:=`     | the already expanded text                    | at assignment                                                         |
| `+=`     | the old value, a space, then the added text  | like the original assignment; like `=` if the variable does not exist |

Example:

```
L = one
R = $(L)
I := $(L)
L = two
I += $(L)
R += $(L)
L = three
```

At the end, `$(R)` is `three three` and `$(I)` is `one two`.

### Where the kernel looks up a name

For `$(name)`, it tries the following, in order:

1. the arguments `$(1)`, `$(2)`… inside a user-defined function;
2. Kconfig variables;
3. built-in functions: `shell`, `info`, `error-if`, `warning-if`, `filename`, `lineno`;
4. environment variables, if no argument is passed;
5. otherwise, an empty string, with no warning.

A Kconfig variable therefore shadows an environment variable of the same name.

## Where a variable can be used

A variable can replace a name, a value or part of a quoted string. Outside quotes, the resulting word gives a single `T_WORD`, or nothing if it is empty.

| Location                              | Example                             | Result              |
| ------------------------------------- | ----------------------------------- | ------------------- |
| Symbol name                           | `config $(n)_X`                     | accepted            |
| Symbol in an expression               | `depends on $(s) && B`              | accepted            |
| Value                                 | `default $(v)`                      | accepted            |
| Quoted string                         | `bool "Enable $(name)"`             | accepted            |
| Path                                  | `source "$(dir)/Kconfig"`           | accepted            |
| Name of the assigned variable         | `$(prefix)_NAME = BAR`              | accepted            |
| Nested reference                      | `$($(prefix)_NAME)`                 | accepted            |
| Alone on its line, empty result       | `$(info,hello)`                     | accepted            |
| Alone on its line, non-empty result   | `$(name)`                           | syntax error        |
| Keyword                               | `$(type) "A"` with `type = bool`    | syntax error        |
| Unquoted prompt                       | `bool $(text)`                      | syntax error        |
| Whole expression                      | `depends on $(e)` with `e = A && B` | accepted, but wrong |
| Comment or `help` text                | `# $(n)`                            | not expanded        |

## Pitfalls

- **Expression in a variable.** With `e = A && B`, `depends on $(e)` looks for a symbol literally named `A && B`. It does not exist, so the option is silently disabled. Use one variable per symbol: `depends on $(a) && $(b)`.
- **Variable defined too late.** `config $(m)_X` placed before `m = LATE` creates the symbol `_X`, without an error.
- **Undefined variable as a value.** `default $(nope)` is a syntax error, because the word disappears.
- **Reassigned variable.** Symbols that have already been read do not change. The same file can therefore be included several times with a different value.
- **Other notations.** `$n` and `${n}` are not references. In a string, `\$(n)` gives the text `$(n)`.
- **Recursion.** `n = $(n)` stops parsing with an error as soon as `n` is used.

## Sources

The code described is from Linux v7.4. The examples were run with its `conf` tool.

- [lexer.l](https://github.com/torvalds/linux/blob/v7.4/scripts/kconfig/lexer.l): tokenization, `expand_token()`
- [preprocess.c](https://github.com/torvalds/linux/blob/v7.4/scripts/kconfig/preprocess.c): variables and functions
- [parser.y](https://github.com/torvalds/linux/blob/v7.4/scripts/kconfig/parser.y): grammar, `conf_parse()`
- [expr.h](https://github.com/torvalds/linux/blob/v7.4/scripts/kconfig/expr.h): `struct menu`, `struct symbol`
- [kconfig-macro-language.rst](https://github.com/torvalds/linux/blob/v7.4/Documentation/kbuild/kconfig-macro-language.rst): official documentation
