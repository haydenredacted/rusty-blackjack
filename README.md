# Rusty Blackjack
A simple, command-line based game of Blackjack, written in Rust.

## How to Run
First, make sure you have [Rust installed](https://rust-lang.org/learn/get-started/). Then, clone/download the repo and then run in the base directory:
```bash
cargo run
```

## Rules of Blackjack
The main goal of blackjack is to get the grand total of all your cards as close to 21 without surpassing it. If you surpass 21, you "bust" and lose the round, although the dealer can do the same!
- You are dealt two cards you can see and the dealer gets dealt two cards, although you can only see one of them.
- You can either `hit` to draw another card or you can `stand` to allow the dealer to start drawing cards.
- The dealer will contine to draw cards until they reach 17, in which they will stop.
- Highest score (without breaking 21) wins!
