use laravel::Application;
use laravel::config::Env;
use laravel::http::client;
use laravel_rust_mention_me::{
    MentionMe, MentionMeConfig, MentionMeError, MentionMeServiceProvider,
};
use serde_json::{Value, json};

fn mention_me() -> MentionMe {
    MentionMe::new(MentionMeConfig {
        api_key: "tok".into(),
        ..MentionMeConfig::default()
    })
}

fn app() -> Application {
    Application::configure()
        .replace_env(Env::default())
        .create()
}

#[tokio::test]
async fn redeems_with_only_the_given_fields() {
    app()
        .scope(async || {
            let http = client::fake().with("*", json!({ "ok": true }));
            mention_me()
                .redeem_reward("c1", None, Some("ORD-1"))
                .await
                .unwrap();

            let sent = http.sent();
            assert_eq!(
                sent[0].url(),
                "https://api.mention-me.com/api/v2/referrer/c1/rewards/redeem"
            );
            assert_eq!(sent[0].header("authorization"), Some("Bearer tok"));
            let body: Value = sent[0].json().unwrap();
            assert_eq!(body, json!({ "order_number": "ORD-1" }));
        })
        .await;
}

#[tokio::test]
async fn errors_carry_the_message() {
    app()
        .scope(async || {
            let _http = client::fake().with(
                "*",
                client::response()
                    .status(404)
                    .json(json!({ "message": "No referrer" })),
            );
            let Err(MentionMeError::Api { status, message }) = mention_me().get_rewards("c1").await
            else {
                panic!("expected an API error");
            };
            assert_eq!((status, message.as_str()), (404, "No referrer"));
        })
        .await;
}

#[tokio::test]
async fn provider_registers_the_client() {
    let env = Env::from_iter::<Vec<(String, String)>>(vec![(
        "MENTIONME_BASE_URL".into(),
        "http://mm.test/api".into(),
    )]);
    let app = Application::configure()
        .replace_env(env)
        .with_providers(|providers| {
            providers.add(MentionMeServiceProvider);
        })
        .create();
    app.scope(async || {
        let http = client::fake();
        let mm = laravel::container::resolve::<MentionMe>().await.unwrap();
        mm.get_referral("r1").await.unwrap();
        http.assert_sent(|r| r.url() == "http://mm.test/api/referral/r1");
    })
    .await;
}
