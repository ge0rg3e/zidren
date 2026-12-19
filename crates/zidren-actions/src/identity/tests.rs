use crate::{Context, Orm, Params, Query, mail::Mailer, organizations::Role};
use std::sync::Arc;
#[tokio::test]
#[ignore = "requires ZIDREN_AUTH_STORAGE=orm and a disposable ZIDREN_ORM_TEST_URL"]
async fn remote_identity() {
    let orm = Orm::connect(&std::env::var("ZIDREN_ORM_TEST_URL").unwrap())
        .await
        .unwrap();
    assert!(orm.unified().unwrap());
    orm.migrate_identity().await.unwrap();
    orm.migrate_identity().await.unwrap();
    tokio::task::spawn_blocking(move || {
        let (sender, inbox) = std::sync::mpsc::sync_channel(10);
        let start = |token: Option<&str>| {
            Context::start(
                rusqlite::Connection::open_in_memory().unwrap(),
                orm.clone(),
                Params::new(),
                Query::default(),
                token,
                Mailer::Capture(sender.clone()),
                Arc::from([]),
            )
            .unwrap()
        };
        let id = crate::auth::random_token();
        let user = format!("a{}@example.invalid", &id[..16]);
        let member = format!("b{}@example.invalid", &id[..16]);
        let password = "original passphrase";
        let anon = start(None);
        assert!(anon.changed && anon.user.is_none());
        let resumed = start(Some(&anon.token));
        assert!(!resumed.changed && resumed.user.is_none());
        assert_eq!(resumed.token, anon.token);
        let hash = crate::digest(&anon.token);
        anon.identity().execute("UPDATE zidren_sessions SET expires=0 WHERE token_hash=?1", [&hash]).unwrap();
        let replacement = start(Some(&anon.token));
        assert!(replacement.changed && replacement.user.is_none());
        assert_ne!(replacement.token, anon.token);
        let expired: i64 = replacement.identity().query_row(
            "SELECT count(*) FROM zidren_sessions WHERE token_hash=?1", [&hash], |r| r.get(0)
        ).unwrap();
        assert_eq!(expired, 0);
        let mut a = start(None);
        let mut b = start(None);
        a.register(&user, password).unwrap();
        b.register(&member, password).unwrap();
        let mut a = start(Some(&a.token));
        assert_eq!(a.require_user().unwrap().email, user);
        // A read inside a write transaction must see its uncommitted changes.
        let uid = a.require_user().unwrap().id;
        let email = |db: super::Identity<'_>| {
            db.query_row("SELECT email FROM zidren_users WHERE id=?1", [uid], |r| r.get::<_, String>(0)).unwrap()
        };
        {
            let tx = a.identity().transaction().unwrap();
            let temporary = format!("temp{user}");
            tx.execute("UPDATE zidren_users SET email=?1 WHERE id=?2", rusqlite::params![temporary, uid]).unwrap();
            assert_eq!(email(*tx), temporary);
        }
        assert_eq!(email(a.identity()), user);
        if orm.driver() == "postgres" {
            let tx = a.identity().unchecked_transaction().unwrap();
            let settings: (String, String) = tx.query_row(
                "SELECT current_setting('transaction_isolation'), current_setting('transaction_read_only')",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            ).unwrap();
            assert_eq!(settings, ("repeatable read".into(), "on".into()));
            tx.commit().unwrap();
        }
        // The disposable database suite must never write to a configured cloud bucket.
        if std::env::var("ZIDREN_STORAGE_DRIVER").as_deref() == Ok("local")
            && std::env::var_os("ZIDREN_STORAGE_DIR").is_some()
        {
            let file = crate::Upload { name: "test.txt".into(), bytes: "hello".into() };
            let saved = a.storage().upload("tests", &file).unwrap();
            assert_eq!(a.storage().list("tests").unwrap()[0].size, 5);
            assert!(b.storage().get(&saved.id).is_err());
            assert!(b.storage().delete(&saved.id).is_err());
            a.storage().temporary_url(&saved.id, 60).unwrap();
            assert!(a.storage().get(&saved.id).unwrap().shared);
            a.storage().revoke(&saved.id).unwrap();
            assert!(!a.storage().get(&saved.id).unwrap().shared);
            a.storage().delete(&saved.id).unwrap();
            assert!(a.storage().list("tests").unwrap().is_empty());
        }
        let cache = a.cache();
        cache.put("test", crate::json!([1, 2]), 60).unwrap();
        assert_eq!(b.cache().get("test").unwrap(), Some(crate::json!([1, 2])));
        cache.put("test", crate::json!(true), 30).unwrap();
        assert_eq!(cache.get("test").unwrap(), Some(crate::json!(true)));
        cache.forget("test").unwrap();
        assert!(cache.get("test").unwrap().is_none());
        let job = a.jobs().dispatch("count", crate::json!({"n": 42})).unwrap();
        assert!(b.jobs().get(&job).is_err());
        assert!(b.jobs().cancel(&job).is_err());
        assert_eq!(a.jobs().recent().unwrap()[0].status, "queued");
        assert!(crate::jobs::process(&start(None), |ctx, job| {
            assert!(ctx.user.is_none());
            Ok(job.payload.clone())
        }).unwrap());
        assert_eq!(a.jobs().get(&job).unwrap().output["n"], 42);
        let later = a.jobs().delay(60).dispatch("count", crate::json!({})).unwrap();
        a.jobs().cancel(&later).unwrap();
        assert_eq!(a.jobs().get(&later).unwrap().status, "cancelled");
        let mut plan = crate::Schedule::default();
        plan.job("sync", crate::json!({"n": 7})).key(&id).every(300).unwrap();
        let worker = start(None);
        assert_eq!(plan.tick(&worker).unwrap().1, 0);
        worker.identity().execute("UPDATE zidren_schedules SET next_at=unixepoch()-1 WHERE schedule_key=?1", [&id]).unwrap();
        assert_eq!(plan.tick(&worker).unwrap().1, 1);
        assert_eq!(plan.tick(&worker).unwrap().1, 0);
        assert!(crate::jobs::process(&worker, |_,job| {
            assert!(job.user_id.is_none());
            assert_eq!(job.payload["n"], 7);
            Ok(crate::json!("done"))
        }).unwrap());
        let state = worker.jobs().schedule_status(&id).unwrap().unwrap();
        assert_eq!(state.dispatches, 1);
        assert_eq!(state.last_status.as_deref(), Some("completed"));
        let customer = format!("cus_{id}");
        let account = a.require_user().unwrap().id;
        crate::stripe::merchant::check_operation_storage(&a, &id);
        a.identity()
            .execute(
                "INSERT INTO zidren_stripe_customers(user_id,live,request_key,customer_id)
             VALUES(?1,0,?2,?3)",
                (account, &id, &customer),
            )
            .unwrap();
        let event: crate::StripeEvent = serde_json::from_value(crate::json!({
            "id":format!("evt_{id}"),"type":"checkout.session.completed","livemode":false,
            "data":{"object":{"customer":customer}}
        }))
        .unwrap();
        let result = event
            .clone()
            .dispatch(&a, |ctx, event| Ok(crate::json!(event.user_id(ctx)?)))
            .unwrap();
        assert_eq!(result, account);
        let duplicate = event
            .dispatch(&a, |_, _| panic!("duplicate event ran twice"))
            .unwrap();
        assert_eq!(duplicate["duplicate"], true);
        assert!(a.auth().get_session().unwrap().unwrap().has_password);
        assert_eq!(a.auth().list_sessions().unwrap().len(), 1);
        assert!(a.auth().list_passkeys().unwrap().is_empty());
        for ctx in [&mut a, &mut b] {
            ctx.request_verification().unwrap();
            ctx.verify_email(&inbox.try_recv().unwrap().code).unwrap();
            assert!(ctx.email_verified().unwrap());
        }
        let org = a.auth_mut().create_organization("Nord ✅").unwrap();
        let aborted: crate::Result<()> = a.with_organization(&org, Role::Owner, |tx, _| {
            tx.execute(
                "UPDATE zidren_organizations SET name=?1 WHERE id=?2",
                ["rollback", &org],
            )?;
            Err(crate::Error::Forbidden)
        });
        assert!(matches!(aborted, Err(crate::Error::Forbidden)));
        assert_eq!(
            a.auth().active_organization().unwrap().unwrap().name,
            "Nord ✅"
        );
        a.require_role(Role::Owner).unwrap();
        let org_customer=format!("cus_org_{id}");
        a.identity().execute(
            "INSERT INTO zidren_stripe_organizations(organization_id,live,request_key,customer_id) VALUES(?1,0,?2,?3)",
            (&org,&id,&org_customer)).unwrap();
        let org_event: crate::StripeEvent=serde_json::from_value(crate::json!({
            "id":format!("evt_org_{id}"),"type":"checkout.session.completed","livemode":false,
            "data":{"object":{"customer":org_customer}}
        })).unwrap();
        assert_eq!(org_event.organization_id(&a).unwrap(),Some(org.clone()));
        assert!(org_event.user_id(&a).unwrap().is_none());
        assert!(a.stripe().organization(&org).is_ok());
        let team = a.auth_mut().create_team(&org, "Design").unwrap();
        a.auth_mut().invite_to_team(&org, &team, &member).unwrap();
        let code = inbox.try_recv().unwrap().code;
        assert_eq!(b.auth().pending_invitations().unwrap().len(), 1);
        b.auth_mut().accept_invitation(&code).unwrap();
        assert!(b.auth_mut().accept_invitation(&code).is_err());
        assert!(b.require_role(Role::Admin).is_err());
        assert!(b.stripe().organization(&org).is_err());
        assert!(b.payments().organization(&org).is_ok());
        if std::env::var("STRIPE_SECRET_KEY").as_deref() == Ok("sk_test_zidren_local")
            && std::env::var("ZIDREN_STRIPE_PLANS").as_deref() == Ok("pro:subscription:price_P")
        {
            let payload = crate::json!([{
                "id":"sub_demo","status":"active","cancel_at_period_end":false,
                "items":{"data":[{"price":{"id":"price_P"},"current_period_end":4102444800_i64}]}
            }]).to_string();
            a.identity().execute(
                "INSERT INTO zidren_stripe_snapshots(customer_id,live,revision,payload,synced)
                 VALUES(?1,0,?2,?3,unixepoch())", (&org_customer,&id,&payload)).unwrap();
            a.identity().execute(
                "INSERT INTO zidren_stripe_snapshots(customer_id,live,revision,payload,synced)
                 VALUES(?1,0,?2,'[]',unixepoch())", (&customer,&id)).unwrap();
            let intent=format!("pi_{id}");
            a.identity().execute(
                "INSERT INTO zidren_credit_orders(session_id,live,customer_id,price_id,amount,currency,credits,intent_id)
                 VALUES(?1,0,?2,'price_P',200,'ron',8,?3)",(&id,&org_customer,&intent)).unwrap();
            a.identity().execute(
                "INSERT INTO zidren_credit_balances(customer_id,live,balance) VALUES(?1,0,8)", [&org_customer]).unwrap();
            let wallet=b.payments().organization(&org).unwrap();
            assert_eq!(b.payments().credits().unwrap(),0);
            assert_eq!(wallet.credits().unwrap(),8);
            assert!(wallet.spend_credits(3,"export-01").unwrap());
            assert!(!wallet.spend_credits(3,"export-01").unwrap());
            assert!(wallet.spend_credits(4,"export-01").is_err());
            assert!(wallet.spend_credits(6,"export-02").is_err());
            assert_eq!(a.payments().organization(&org).unwrap().credits().unwrap(),5);
            let refund:crate::StripeEvent=serde_json::from_value(crate::json!({
                "id":format!("evt_refund_{id}"),"type":"charge.refunded","livemode":false,
                "data":{"object":{"customer":org_customer,"payment_intent":intent,"refunded":true}}
            })).unwrap();
            refund.dispatch(&a,|_,_|Ok(crate::json!({}))).unwrap();
            assert_eq!(wallet.credits().unwrap(),-3);
            for ctx in [&a,&b] {
                assert!(!ctx.payments().has_plan("pro").unwrap());
                ctx.payments().organization(&org).unwrap().require_plan("pro").unwrap();
            }
        }
        let directory = a.auth().organization_directory().unwrap().unwrap();
        assert_eq!(directory.teams[0].members.len(), 1);
        assert_eq!(a.auth().list_organizations().unwrap().len(), 1);
        assert!(!a.auth().organization_audit_log().unwrap().is_empty());
        let recipient = b.require_user().unwrap().id;
        a.auth_mut()
            .change_member_role(&org, recipient, Role::Admin)
            .unwrap();
        a.auth_mut()
            .request_ownership_transfer(&org, recipient)
            .unwrap();
        let proof = inbox.try_recv().unwrap().code;
        let transfer = a
            .auth()
            .organization_directory()
            .unwrap()
            .unwrap()
            .transfer
            .id;
        a.auth_mut()
            .confirm_ownership_transfer(&org, &transfer, &proof, "")
            .unwrap();
        b.auth_mut()
            .accept_ownership_transfer(&org, &transfer, "")
            .unwrap();
        assert!(a.require_role(Role::Owner).is_err());
        b.require_role(Role::Owner).unwrap();
        assert!(b.stripe().organization(&org).is_ok());
        assert!(a.stripe().organization(&org).is_err());
        b.auth_mut().delete_team(&org, &team).unwrap();
        let old = a.token.clone();
        a.logout().unwrap();
        assert!(start(Some(&old)).user.is_none());
        a.login(&user, password).unwrap();
        assert!(a.auth().get_session().unwrap().is_some());
        a.change_password(password, "a better passphrase").unwrap();
        let prior = a.token.clone();
        let mut reset = start(None);
        reset.request_password_reset(&user).unwrap();
        let proof = inbox.try_recv().unwrap().code;
        reset.reset_password(&proof, password).unwrap();
        assert!(reset.reset_password(&proof, password).is_err());
        assert!(start(Some(&prior)).user.is_none());
        reset.guest().unwrap();
        assert!(reset.is_guest().unwrap());
        reset.logout().unwrap();
        for _ in 0..8 {
            reset.limit(&id).unwrap();
        }
        assert!(matches!(reset.limit(&id), Err(crate::Error::Invalid(_))));
        assert!(a.db.prepare("SELECT * FROM zidren_users").is_err());
    })
    .await
    .unwrap();
}
