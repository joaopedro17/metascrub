# metascrub-text

The wording of [MetaScrub](https://github.com/joaopedro17/metascrub)'s reports: it turns what the engine found into plain-language sentences.

This library is published only because the `metascrub` command needs it. Its API isn't stable: any release may change it. To use MetaScrub, install the command:

```bash
cargo install metascrub --locked
```

Scripts can rely on the command's options, exit codes and `--json` output, which follow [Semantic Versioning](https://github.com/joaopedro17/metascrub#stability).

Licensed under either of the MIT license or the Apache License, Version 2.0, at your option.
