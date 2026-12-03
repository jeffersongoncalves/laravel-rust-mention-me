![Laravel Rust Mention Me](banners/laravel-rust-mention-me.png)

# Laravel Rust Mention Me

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-mention-me?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-mention-me/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-mention-me/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-mention-me/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-mention-me?style=flat-square)](LICENSE.md)

[Mention Me](https://www.mention-me.com) referral API client for [Laravel for Rust](https://laravel.com/rust): referrer offers, referrals, share links, rewards and referees. Built on the framework's HTTP client — `laravel::http::client::fake()` works in your tests.

Rust port of [jeffersongoncalves/laravel-mention-me](https://github.com/jeffersongoncalves/laravel-mention-me).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-mention-me = { git = "https://github.com/jeffersongoncalves/laravel-rust-mention-me" }
```

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_rust_mention_me::MentionMeServiceProvider);
    })
```

## Configuration

| Env | Default |
|---|---|
| `MENTIONME_API_KEY` | — (bearer token) |
| `MENTIONME_BASE_URL` | `https://api.mention-me.com/api/v2` |

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_mention_me::{MentionMe, MentionMeError};
use serde_json::json;

async fn example(mm: Inject<MentionMe>) -> Result<(), MentionMeError> {
    mm.create_referrer_offer(json!({ "customer": { "emailAddress": "ada@acme.com" } })).await?;
    mm.get_referral("ref-1").await?;
    mm.list_referrals("cust-1").await?;
    mm.get_share_links("cust-1").await?;
    mm.get_rewards("cust-1").await?;
    mm.redeem_reward("cust-1", Some("reward-1"), Some("ORD-42")).await?;
    mm.create_referee(json!({ "customer": { "emailAddress": "bob@acme.com" } })).await?;
    Ok(())
}
```

Every call returns `serde_json::Value`. `MentionMeError` is `Api { status, message }` or `Http`.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
