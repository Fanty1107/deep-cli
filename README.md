### Translate Tool

- Probably works on windows
- You can chose which language for translating
- Uses deepl api for translating so get a key for free
- Api auto detect source language

#### Usage/Compile
- For compiling make sure to have cargo and rustc
```bash
    git clone https://github.com/Fanty1107/tls-dpl.git
    cd tls-dpl
    cargo build --release
    
    cargo run -- [text] -l[lang] [-v or --verbose, -h or --help]
    or
    deep-cli [text] -l[lang] [-v or --verbose, -h or --help]
```
