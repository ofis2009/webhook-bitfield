# webhook-bitfield

Webhook payloads often pack a handful of booleans into one integer. This tool
maps the bits back to names so logs and fixtures stay readable.

## Behavior

- Fields are assigned from the least significant bit upward.
- Use `name@bit` to pin a field to an explicit bit; the next implicit field
  continues from that bit.
- Values accept decimal (`11`) or hex (`0x0b`) input.
- Bits are limited to 0..63 and duplicate names or bits are rejected.
- With `-` or `--stdin`, one value is read per line using a buffered reader.
- Blank lines and lines starting with `#` are ignored in stdin mode.

## Usage

```console
$ cargo run -- 11 --fields signature_valid,retry,replay,compressed
11: signature_valid=true retry=true replay=false compressed=true
```

Read several webhook flag words from a file:

```console
$ printf '11\n0x05\n' | cargo run -- - --fields signature_valid,retry,replay,compressed
11: signature_valid=true retry=true replay=false compressed=true
5: signature_valid=true retry=false replay=true compressed=false
```

Pin a field when the payload layout is fixed:

```console
$ cargo run -- 4 --fields a@2,b,c
4: a=true b=false c=false
```

## Caveats

The decoder is read-only and prints plain text; it does not validate whether a
bit is meaningful for a specific webhook event. Mask order is the only layout
contract.

## Tests

```console
$ cargo test
```
