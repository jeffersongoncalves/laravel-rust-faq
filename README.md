![Laravel Rust FAQ](banners/laravel-rust-faq.png)

# Laravel Rust FAQ

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-faq?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-faq/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-faq/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-faq/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-faq?style=flat-square)](LICENSE.md)

Translatable FAQs for [Laravel for Rust](https://laravel.com/rust):

- `faq_categories`: translatable name, unique slug, order, active flag
- `faqs`: translatable question and answer, optional category (set to null when the category is deleted), order, active flag
- `active()` / `ordered()` scopes and a locale fallback

Rust port of [jeffersongoncalves/laravel-faq](https://github.com/jeffersongoncalves/laravel-faq).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## How it differs from the PHP package

- spatie/laravel-translatable is replaced by [`Translations`](src/translations.rs): the column is the same JSON locale map (`{"en":"..","pt_BR":".."}`), so a database shared with the PHP app reads the same.
- Table names are fixed (`faq_categories`, `faqs`): the PHP `faq.table_names` config is not ported.
- Relations are async methods: `faq.category().await?`, `category.faqs().await?`. The slug route key is `FaqCategory::find_by_slug(slug)`.

## Installation

```toml
[dependencies]
jeffersongoncalves-laravel-rust-faq = "0.1"
```

```rust
use laravel_rust_faq::FaqServiceProvider;

.with_providers(|providers| {
    providers.add(FaqServiceProvider);
})
```

The provider registers the migration and the locales config.

| Env | Default | What it does |
|---|---|---|
| `APP_AVAILABLE_LOCALES` | | Comma list of the translatable locales, e.g. `en,pt_BR` |
| `APP_LOCALE` | `en` | The only locale when `APP_AVAILABLE_LOCALES` is empty |
| `APP_FALLBACK_LOCALE` | `en` | Tried when a locale has no text |

## Usage

```rust
use laravel::model::create;
use laravel_rust_faq::{Faq, FaqCategory, Locales, Translations};

let name = Translations::from([("en", "Billing"), ("pt_BR", "Faturamento")]);
let billing = create!(FaqCategory { name, slug: "billing" }).await?;

let question = Translations::from([("en", "How do I pay?")]);
let answer = Translations::from([("en", "With a card.")]);
create!(Faq { faq_category_id: Some(billing.id), question, answer, order: 1 }).await?;

for faq in Faq::active_ordered().get().await? {
    // "pt_BR" missing → APP_FALLBACK_LOCALE → any non-empty text
    let question = faq.question.translate("pt_BR").unwrap_or_default();
}

let locales = Locales::current().available; // for your admin form
```

`Translations` has `get(locale)` (exact, no fallback), `set(locale, text)`, `locales()`, `translate(locale)` and `translate_with(locale, fallback)` (no app context needed). Scopes return a query builder: `Faq::active()`, `Faq::ordered()`, `Faq::active_ordered()` (same on `FaqCategory`).

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
