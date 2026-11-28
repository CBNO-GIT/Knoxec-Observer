# Knoxec Sharing Technology

**English** | [Nederlands](SHARING.nl.md)

Knoxec Sharing Technology is how Observer sends notes from one computer to another on the same network. There is no server and no account. Only someone who knows the code can read what you send.

It is built from published, well-studied cryptography (SPAKE2 and ChaCha20-Poly1305) through open source libraries. Knoxec did not invent its own encryption. The design follows [Magic Wormhole](https://github.com/magic-wormhole/magic-wormhole), a file transfer tool that works the same way. The code is in [core/src/share.rs](../core/src/share.rs).

## In short

- Your notes go straight from your computer to the receiver's. Nothing passes through a server.
- Someone on the same Wi-Fi who records all traffic sees scrambled bytes. They can't read the notes, and they can't work out the code from the recording later.
- Someone who tries to guess the code gets three tries in total. Then sharing stops.
- Audio is never shared. The full transcript and your own notes only go along if you tick them.

## Step by step

1. You click Share. Observer makes a code such as `47-382915`. The first two digits are a channel number, the last six are the secret. Tell the receiver the code out loud or show them your screen.
2. About once a second, your computer announces on the local network: "Observer, channel 47, port 50123". That is all the announcement contains. No title, no name, no part of the secret.
3. The receiver clicks Receive and types the code. Their Observer listens for channel 47 and connects to your computer. If the network blocks these announcements, the receiver types the address that is shown under your code.
4. Both computers run SPAKE2 with the whole code as the password. Each side sends one message. If both used the same code, both end up with the same key. If not, the keys differ and nothing gets through. The messages look random. A recording of them gives an attacker nothing to test guesses against afterwards. That is the reason for SPAKE2: if Observer simply turned the code into a key with a hash, anyone with a recording could try all million codes in a second.
5. From that key, each side derives two keys, one for each direction.
6. The receiver goes first and sends a short message encrypted with its key. That proves it knows the code. Only then does your computer send the notes.
7. The notes are encrypted and authenticated with ChaCha20-Poly1305. If anyone changes a single bit on the way, the receiver rejects everything with "The received data is damaged or was altered."
8. The receiver confirms, also encrypted, that everything arrived. Your screen then shows "Sent".

## Limits

- One receiver per code. After one successful transfer, sharing stops.
- Three wrong attempts, then sharing stops. Anything that connects with a wrong code counts, and you see a warning after each one.
- Ten minutes, then sharing stops.
- At most 64 MB per share.

Someone on your network who did not hear the code can see the channel number, but still has to guess the six secret digits. With three tries, that is a 3 in 1,000,000 chance, and you would see the warnings.

## What someone on the network can see

- that a computer is sharing with Observer, with a channel number and a port
- the IP addresses of both computers
- roughly how much encrypted data was sent, and when

They can't see the title, the content, any names, or the secret part of the code.

## After receiving

The notes go into the receiver's library and are stored encrypted, like their own notes. If the receiver uses Observer in another language, their own language model translates the notes on their own computer. Nothing is sent anywhere for that. Quotes and the transcript stay in the original language.

## What it does not protect against

- Someone who hears or sees the code can fetch the notes if they connect before the person you meant. So say the code out loud or show your screen, and don't post it in a group chat. If your screen says "Sent" but your friend got nothing, someone else took it.
- Malware on either computer. Encryption protects the way between the two computers, not the computers themselves.
- Sharing between different networks. There is no relay over the internet, on purpose. If the Wi-Fi keeps devices apart (common at schools), use a phone hotspot.

## Tests

The tests in `core/src/share.rs` check that:

- the right code transfers the notes, and wrong codes are counted
- three wrong codes stop sharing
- changed data is rejected
- the announcement contains only the channel and the port
- garbage input and stopping halfway are handled

Run them with `cargo test -p scribe_core --lib share`.

## Technical details

- Key exchange: SPAKE2 over Ed25519, symmetric mode, identity `observer-share-v1` (Rust crate `spake2` 0.4)
- One key per direction: SHA-256 over a fixed label, the direction and the shared key
- Encryption: ChaCha20-Poly1305 with a random 12-byte nonce per message (Rust crate `chacha20poly1305` 0.11)
- Connection: TCP, starting with `OBSV1`, every message prefixed with its length
- Announcement: UDP broadcast on port 47321, text `OBSERVER1 <channel> <port>`

## Found a problem?

See [SECURITY.md](../SECURITY.md) for how to report it.
