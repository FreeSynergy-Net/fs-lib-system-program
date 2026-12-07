# fs-lib-system-program

Starts a program of the system and hands it a private file.

- `Commander` / `SystemCommander`: runs a program given by its absolute path (never searched on the `PATH`), standard input closed, `LC_ALL=C` and a fixed `PATH`. A start as the user inherits nothing else; the start of `pkexec` keeps the rest of the environment for now.
- `Ended`: exit code, output, and the last 2 KiB of the error output.
- `run_as_root`: `/usr/bin/pkexec <program> <args>`. The person confirms; no password passes through here.
- `PrivateFile`: folder 0700 (never a link), file 0600, random name, created exclusively, removed when the value is dropped. Windows: not ported, writes nothing.
- feature `fake`: a commander that starts nothing and writes down what it was asked.

Not here: anything about packages, reading output, refusals of a contract, retries, cancelling a running program.

Known limit: a process of the same user can still swap the file while a prompt is open.

Not released and not published.

Pattern: Strategy. Licence: MIT OR Apache-2.0. Claude (Anthropic) helped write this code.
