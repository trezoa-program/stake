<p align="center">
  <a href="https://trezoa.com">
    <img alt="Trezoa" src="https://github.com/user-attachments/assets/534af75d-6347-48dc-8943-129423b2ba63" height="80" />
  </a>
</p>

# Trezoa Stake Interface

This crate contains instructions and constructors for interacting with the [Stake program](https://docs.trezoa.xyz/runtime/programs/#stake-program).

The Stake program can be used to create and manage accounts representing stake and rewards for delegations to validators.

## Getting Started

From your trezoa folder:

```bash
cargo add trezoa-stake-interface --features bincode
```

This will add the `trezoa-stake-interface` dependency with the `bincode` feature enabled to your `Cargo.toml` file. The `bincode` feature contains the instruction constructors to create instructions for the Stake program.

## Documentation

Read more about the Stake program on the crate [documentation](https://docs.rs/trezoa-stake-interface/latest/trezoa_stake_interface/).