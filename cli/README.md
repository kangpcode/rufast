# rufast-cli

Command-line interface for the [Rufast](https://github.com/kangpcode/rufast) framework.

```sh
rufast new myapp --db sqlite
rufast make:model User -m
rufast migrate
rufast migrate:fresh --seed
rufast db:seed
rufast route:list --json
rufast compile --target all
rufast key:generate
rufast doctor
```

Global flags: `--verbose`, `--quiet`, `--no-ansi`, `--json`.

License: MIT OR Apache-2.0.