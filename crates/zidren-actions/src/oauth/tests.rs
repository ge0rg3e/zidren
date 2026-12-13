use super::*;
use axum::routing::post;

async fn configured(selection: &str) -> io::Result<Providers> {
    Providers::load(false, |key| match key {
        "ZIDREN_AUTH_PROVIDERS" => Some(selection.into()),
        "ZIDREN_AUTH_URL" => Some("http://127.0.0.1:3000".into()),
        _ if key.ends_with("_CLIENT_ID") => Some("app-id".into()),
        _ if key.ends_with("_CLIENT_SECRET") => Some("private-value".into()),
        _ => None,
    })
    .await
}

#[tokio::test]
async fn selection_is_explicit_and_credentials_stay_private() {
    assert!(configured("").await.unwrap().public.is_empty());
    assert!(configured("unknown").await.is_err());
    assert!(configured("github,github").await.is_err());
    assert!(configured("oidc:google").await.is_err());
    assert!(server_url("http://example.org", false).is_err());
    assert!(server_url("http://127.0.0.1", true).is_err());
    assert!(server_url("https://user@host", true).is_err());
    let providers = configured("github,google,gitlab,discord,linkedin,slack,dropbox")
        .await
        .unwrap();
    let data = json!(&*providers.public);
    assert_eq!(data.as_array().unwrap().len(), 7);
    assert_eq!(
        data[0],
        json!({"id":"github","name":"GitHub","url":"/_zidren/auth/github"})
    );
    assert!(!data.to_string().contains("private-value"));
    assert_eq!(
        providers.enabled["github"].callback,
        "http://127.0.0.1:3000/_zidren/auth/github/callback"
    );
}

#[test]
fn custom_issuers_pin_the_origin_and_require_s256() {
    let issuer = "https://login.example.org/realm";
    let valid = json!({
        "issuer": issuer, "authorization_endpoint": "https://login.example.org/authorize",
        "token_endpoint": "https://login.example.org/token",
        "userinfo_endpoint": "https://login.example.org/userinfo",
        "code_challenge_methods_supported": ["S256"]
    });
    assert!(metadata(issuer, "Test".into(), &valid).is_ok());
    for key in [
        "issuer",
        "authorization_endpoint",
        "token_endpoint",
        "userinfo_endpoint",
        "code_challenge_methods_supported",
    ] {
        let mut bad = valid.clone();
        bad[key] = json!("https://other.example.org");
        assert!(metadata(issuer, "Test".into(), &bad).is_err());
    }
}

#[tokio::test]
async fn sign_in_exchanges_a_single_use_code_and_rotates_the_session() {
    let mut providers = configured("github,google").await.unwrap();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let provider = providers.enabled.get_mut("github").unwrap();
    // Only the test can replace the fixed provider transport.
    provider.client = Client::builder().no_proxy().build().unwrap();
    provider.endpoints.token = Url::parse(&format!("{base}/token")).unwrap();
    provider.endpoints.profile = Url::parse(&format!("{base}/user")).unwrap();
    provider.endpoints.kind = Profile::GitHub(Url::parse(&format!("{base}/emails")).unwrap());
    let mock = Router::new()
        .route("/token",post(|body:String| async move {
            let form = Query::parse(&body);
            assert_eq!(form.get("client_secret"),Some("private-value"));
            assert_eq!(form.get("redirect_uri"),Some("http://127.0.0.1:3000/_zidren/auth/github/callback"));
            assert_eq!(form.get("code_verifier").unwrap().len(),64);
            json!({"access_token":form.get("code").unwrap()}).to_string()
        }))
        .route("/user",axum::routing::get(|headers:HeaderMap| async move {
            let id = match headers[header::AUTHORIZATION].to_str().unwrap() {
                "Bearer first" => 1,
                "Bearer collision" => 2,
                "Bearer unverified" => 3,
                _ => panic!("missing bearer token")
            };
            json!({"id":id}).to_string()
        }))
        .route("/emails",axum::routing::get(|headers:HeaderMap| async move {
            json!([{"primary":false,"verified":true,"email":"other@example.org"},
                {"primary":true,"verified":headers[header::AUTHORIZATION]!="Bearer unverified","email":"Jane@example.org"}]).to_string()
        }));
    let task = tokio::spawn(async move { axum::serve(listener, mock).await.unwrap() });
    let file = tempfile::NamedTempFile::new().unwrap();
    db::migrate(file.path(), &[]).unwrap();
    let orm = Orm::test_pool();
    tokio::task::spawn_blocking(move || {
        let session = || {
            Context::start(
                db::open(file.path()).unwrap(),
                orm.clone(),
                Params::new(),
                Query::default(),
                None,
                mail::Mailer::Off,
                providers.public.clone(),
            )
            .unwrap()
        };
        let mut ctx = session();
        let provider = &providers.enabled["github"];
        let begin = |ctx: &mut Context, code: &str| {
            let url = provider.begin(ctx).unwrap();
            let query = Query::parse(url.query().unwrap());
            assert!(!url.as_str().contains("private-value"));
            let verifier: String = ctx
                .db
                .query_row(
                    "SELECT verifier FROM zidren_oauth_states WHERE session=?1",
                    [digest(&ctx.token)],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(
                query.get("code_challenge").unwrap(),
                URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
            );
            ctx.query = Query::parse(&format!(
                "code={code}&state={}",
                query.get("state").unwrap()
            ));
        };
        let old = ctx.token.clone();
        begin(&mut ctx, "first");
        let mut other = session();
        std::mem::swap(&mut other.query, &mut ctx.query);
        assert!(matches!(
            provider.complete(&mut other),
            Err(Error::Forbidden)
        ));
        std::mem::swap(&mut other.query, &mut ctx.query);
        assert!(matches!(
            providers.enabled["google"].complete(&mut ctx),
            Err(Error::Forbidden)
        ));
        provider.complete(&mut ctx).unwrap();
        assert_ne!(ctx.token, old);
        assert!(ctx.email_verified().unwrap());
        assert!(!ctx.auth().get_session().unwrap().unwrap().has_password);
        assert!(matches!(
            ctx.auth_mut().change_password("unused", "a new password"),
            Err(Error::Forbidden)
        ));
        let id = ctx.require_user().unwrap().id;
        assert_eq!(ctx.require_user().unwrap().email, "jane@example.org");
        assert!(matches!(provider.complete(&mut ctx), Err(Error::Forbidden)));
        ctx.logout().unwrap();
        for code in ["unverified", "collision"] {
            begin(&mut ctx, code);
            assert!(matches!(
                provider.complete(&mut ctx),
                Err(Error::Invalid(_))
            ));
            assert!(ctx.user.is_none());
            assert!(matches!(provider.complete(&mut ctx), Err(Error::Forbidden)));
        }
        begin(&mut ctx, "first");
        ctx.db
            .execute("UPDATE zidren_oauth_states SET expires=0", [])
            .unwrap();
        assert!(matches!(provider.complete(&mut ctx), Err(Error::Forbidden)));
        begin(&mut ctx, "first");
        provider.complete(&mut ctx).unwrap();
        assert_eq!(ctx.require_user().unwrap().id, id);
    })
    .await
    .unwrap();
    task.abort();
}
