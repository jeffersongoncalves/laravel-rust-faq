use laravel::config::Env;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel_rust_faq::{Faq, FaqCategory, FaqServiceProvider, Locales, Translations};

fn app() -> Application {
    Application::configure()
        .replace_env(Env::from_iter([
            ("APP_ENV", "testing"),
            ("APP_AVAILABLE_LOCALES", "en,pt_BR"),
            ("DB_CONNECTION", "primary"),
            ("DATABASE_URL", "sqlite::memory:"),
        ]))
        .with_providers(|providers| {
            providers.add(FaqServiceProvider);
        })
        .refresh_database()
        .create()
}

async fn category(slug: &str, order: i64, is_active: bool) -> laravel::Result<FaqCategory> {
    let name = Translations::from([("en", "Billing")]);
    create!(FaqCategory {
        name,
        slug: slug.to_owned(),
        order,
        is_active,
    })
    .await
}

async fn faq(faq_category_id: Option<i64>, order: i64, is_active: bool) -> laravel::Result<Faq> {
    let (question, answer) = (
        Translations::from([("en", "Question?")]),
        Translations::from([("en", "Answer.")]),
    );
    create!(Faq {
        faq_category_id,
        question,
        answer,
        order,
        is_active,
    })
    .await
}

#[tokio::test]
async fn registers_the_locales_config() {
    app()
        .scope(async || {
            let locales = Locales::current();
            assert_eq!(locales.available, ["en", "pt_BR"]);
            assert_eq!(locales.fallback, "en");
        })
        .await;
}

#[tokio::test]
async fn stores_and_retrieves_translations_per_locale() {
    app()
        .scope(async || {
            let question = Translations::from([
                ("en", "How do I reset my password?"),
                ("pt_BR", "Como redefino minha senha?"),
            ]);
            let answer = Translations::from([
                ("en", "Click \"forgot password\"."),
                ("pt_BR", "Clique em \"esqueci minha senha\"."),
            ]);
            let created = create!(Faq { question, answer }).await?;
            let faq = Faq::find(created.id).await?.unwrap();
            assert_eq!(faq.question.get("en"), Some("How do I reset my password?"));
            assert_eq!(
                faq.question.get("pt_BR"),
                Some("Como redefino minha senha?")
            );
            assert_eq!(
                faq.answer.translate("pt_BR"),
                Some("Clique em \"esqueci minha senha\".")
            );
            assert!(faq.is_active, "active by default");
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn falls_back_to_the_fallback_locale() {
    app()
        .scope(async || {
            let c = category("billing", 0, true).await?;
            let c = FaqCategory::find(c.id).await?.unwrap();
            assert_eq!(c.name.get("pt_BR"), None);
            assert_eq!(c.name.translate("pt_BR"), Some("Billing"));
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn faqs_belong_to_an_optional_category() {
    app()
        .scope(async || {
            let c = category("billing", 0, true).await?;
            let loose = faq(None, 0, true).await?;
            assert!(loose.category().await?.is_none());
            for _ in 0..3 {
                faq(Some(c.id), 0, true).await?;
            }
            let first = c.faqs().await?.remove(0);
            assert_eq!(first.category().await?.map(|c| c.id), Some(c.id));
            assert_eq!(c.faqs().await?.len(), 3);
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn deleting_a_category_keeps_its_faqs() {
    app()
        .scope(async || {
            let c = category("billing", 0, true).await?;
            let f = faq(Some(c.id), 0, true).await?;
            FaqCategory::query()
                .filter(FaqCategory::id.eq(c.id))
                .delete()
                .await?;
            assert_eq!(Faq::find(f.id).await?.unwrap().faq_category_id, None);
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn scopes_active_and_ordered() {
    app()
        .scope(async || {
            let second = faq(None, 2, true).await?;
            let first = faq(None, 1, true).await?;
            faq(None, 0, false).await?;
            assert_eq!(Faq::active().count().await?, 2);
            assert_eq!(
                Faq::active_ordered().pluck(Faq::id).await?,
                vec![first.id, second.id]
            );
            assert_eq!(Faq::ordered().get().await?.len(), 3);

            let b = category("b", 2, true).await?;
            let a = category("a", 1, true).await?;
            category("hidden", 0, false).await?;
            assert_eq!(FaqCategory::active().count().await?, 2);
            assert_eq!(
                FaqCategory::active_ordered().pluck(FaqCategory::id).await?,
                vec![a.id, b.id]
            );
            assert_eq!(
                FaqCategory::find_by_slug("a").await?.map(|c| c.id),
                Some(a.id)
            );
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
