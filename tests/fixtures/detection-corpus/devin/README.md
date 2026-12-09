Labeled Devin screens for `herdr agent eval`. Each folder name is the state the
screens in it should be detected as. Every screen is taken from a detection test
in `src/detect/mod.rs` (the trust prompt from the fix for its trailing-space
match); `finished-reply.txt` has no prompt footer, so it exercises the known-agent
idle fallback.

    herdr agent eval tests/fixtures/detection-corpus/devin --agent devin
