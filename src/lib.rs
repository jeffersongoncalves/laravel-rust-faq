//! Translatable FAQs for Laravel for Rust.
//!
//! Two tables, `faq_categories` and `faqs`. The category name and the question/answer are JSON
//! locale maps ([`Translations`]), the same storage as the PHP package.

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::db::Builder;
use laravel::foundation::ServiceProvider;
use laravel::model::model;
use laravel::time::Timestamp;

mod translations;

pub use translations::{Locales, Translations};

/// A FAQ category, routed by `slug`.
#[model(table = "faq_categories")]
pub struct FaqCategory {
    pub id: i64,
    pub name: Translations,
    pub slug: String,
    #[default]
    pub order: i64,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl FaqCategory {
    /// `is_active = true`.
    pub fn active() -> Builder<Self> {
        Self::query().filter(Self::is_active.eq(true))
    }

    /// Ordered by the `order` column.
    pub fn ordered() -> Builder<Self> {
        Self::query().order_by(Self::order.asc())
    }

    /// The active categories ordered by `order`.
    pub fn active_ordered() -> Builder<Self> {
        Self::active().order_by(Self::order.asc())
    }

    /// The category with this slug (the PHP route key).
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    pub async fn find_by_slug(slug: &str) -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::slug.eq(slug.to_owned()))
            .first()
            .await
    }

    /// The category's FAQs.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    pub async fn faqs(&self) -> laravel::Result<Vec<Faq>> {
        Faq::query()
            .filter(Faq::faq_category_id.eq(self.id))
            .get()
            .await
    }
}

/// A question and its answer, optionally in a category.
#[model(table = "faqs")]
pub struct Faq {
    pub id: i64,
    pub faq_category_id: Option<i64>,
    pub question: Translations,
    pub answer: Translations,
    #[default]
    pub order: i64,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Faq {
    /// `is_active = true`.
    pub fn active() -> Builder<Self> {
        Self::query().filter(Self::is_active.eq(true))
    }

    /// Ordered by the `order` column.
    pub fn ordered() -> Builder<Self> {
        Self::query().order_by(Self::order.asc())
    }

    /// The active FAQs ordered by `order`.
    pub fn active_ordered() -> Builder<Self> {
        Self::active().order_by(Self::order.asc())
    }

    /// The FAQ's category, `None` without one.
    ///
    /// # Errors
    ///
    /// Fails when the query fails.
    pub async fn category(&self) -> laravel::Result<Option<FaqCategory>> {
        match self.faq_category_id {
            Some(id) => FaqCategory::find(id).await,
            None => Ok(None),
        }
    }
}

/// Registers the [`Locales`] config and the migration.
pub struct FaqServiceProvider;

impl ServiceProvider for FaqServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(Locales::from_env(env));
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
    }
}

laravel::db::migrations!(fn migrations = "database/migrations");
