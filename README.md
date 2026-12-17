### Translate Tool

- Probably works on windows
- You can chose which language for translating
- Uses deepl api for translating so get a key for free
- Api auto detect source language
- Put your api key in a shell env DEEP_CLI or in ~/.config/deep-cli/deep.env file or in a .env file in current directory
- If 5mb is high for you, the c version is a alternative it is only 20kb but you need modify the c file for translate another language

#### Usage/Compile
- For compiling make sure to have cargo and rustc
```bash
    git clone https://github.com/Fanty1107/deep-cli.git
    cd deep-cli
    cargo build --release
    
    cargo run -- [text] -l[lang] [-v or --verbose, -h or --help]
    or
    deep-cli [text] -l[lang] [-v or --verbose, -h or --help]
```
