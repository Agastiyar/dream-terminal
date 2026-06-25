# Contributing to Dream Terminal

## How to Contribute

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## Code Style
- Follow Rust standard formatting (`cargo fmt`)
- Fix all clippy warnings (`cargo clippy`)
- Add comments for complex logic

## Testing
- Test on Windows 10 and Windows 11
- Test with different display scaling settings
- Test UTF-8 characters (Cyrillic, CJK, emoji)
- Test all hotkeys and commands

## Building
```bash
cargo build --release