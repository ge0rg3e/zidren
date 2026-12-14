//! Adapt framework-owned, numbered SQL statements. No values are interpolated.
use rusqlite::{Error, Result};

pub(super) fn parameter_count(sql: &str) -> Result<usize> {
    sql.split('?')
        .skip(1)
        .try_fold(0, |max, s| Ok(max.max(number(s)?.0)))
}
pub(super) fn number(s: &str) -> Result<(usize, &str)> {
    let rest = s.trim_start_matches(|c: char| c.is_ascii_digit());
    let n = s[..s.len() - rest.len()]
        .parse()
        .map_err(|_| Error::InvalidQuery)?;
    if !(1..=999).contains(&n) {
        return Err(Error::InvalidQuery);
    }
    Ok((n, rest))
}

pub(super) fn adapt(source: &str, pg: bool) -> Result<String> {
    let mut sql = source
        .trim()
        .replace("o.name COLLATE NOCASE", "lower(o.name)")
        .replace(
            "lower(hex(randomblob(16)))",
            if pg {
                "replace(gen_random_uuid()::text,'-','')"
            } else {
                "LOWER(HEX(RANDOM_BYTES(16)))"
            },
        )
        .replace("UPDATE OR IGNORE", "UPDATE");
    for field in [
        "s.expires-?3",
        "s.expires",
        "created",
        "t.expires",
        "i.expires",
        "expires",
    ] {
        let utc = if pg {
            format!("to_char(to_timestamp({field}) AT TIME ZONE 'UTC','YYYY-MM-DD HH24:MI:SS')")
        } else {
            format!(
                "DATE_FORMAT(TIMESTAMPADD(SECOND,{field},'1970-01-01 00:00:00'),'%Y-%m-%d %H:%i:%s')"
            )
        };
        sql = sql.replace(&format!("datetime({field},'unixepoch')"), &utc);
    }
    if pg {
        sql = sql
            .replace(
                "unixepoch()",
                "floor(extract(epoch from clock_timestamp()))::bigint",
            )
            .replace(
                "SET attempts=attempts+1 WHERE attempts<8",
                "SET attempts=zidren_attempts.attempts+1 WHERE zidren_attempts.attempts<8",
            )
            .replace(
                "ON CONFLICT(organization_id,name) DO NOTHING",
                "ON CONFLICT DO NOTHING",
            );
        if sql.starts_with("INSERT OR REPLACE INTO ") {
            let (key, columns) = match sql["INSERT OR REPLACE INTO ".len()..]
                .split([' ', '(', '\n'])
                .next()
                .unwrap_or_default()
            {
                "zidren_codes" => ("user_id,purpose", "email,code_hash,expires"),
                "zidren_verified" => ("user_id", "email,verified_at"),
                "zidren_totp_setup" => ("session", "secret,expires"),
                "zidren_passkey_challenges" => ("session", "state,expires"),
                "zidren_oauth_states" => ("session", "provider,state_hash,verifier,expires"),
                "zidren_notices" => ("session", "path,message"),
                "zidren_active_organizations" => ("session", "organization_id,user_id"),
                "zidren_ownership_transfers" => (
                    "organization_id",
                    "id,owner,recipient,session,code_hash,expires",
                ),
                _ => return Err(Error::InvalidQuery),
            };
            let updates = columns
                .split(',')
                .map(|col| format!("{col}=excluded.{col}"))
                .collect::<Vec<_>>()
                .join(",");
            sql = sql.replacen("INSERT OR REPLACE", "INSERT", 1);
            sql.push_str(&format!(" ON CONFLICT({key}) DO UPDATE SET {updates}"));
        }
        if sql.starts_with("INSERT OR IGNORE") {
            sql = sql.replacen("INSERT OR IGNORE", "INSERT", 1);
            sql.push_str(" ON CONFLICT DO NOTHING");
        }
        if sql.starts_with("INSERT INTO zidren_users(") {
            sql.push_str(" RETURNING id");
        }
    } else {
        sql = sql
            .replace("unixepoch()/30", "CAST(UNIX_TIMESTAMP() DIV 30 AS SIGNED)")
            .replace("unixepoch()", "UNIX_TIMESTAMP()")
            .replace("INSERT OR REPLACE INTO", "REPLACE INTO")
            .replace("INSERT OR IGNORE INTO", "INSERT INTO");
        if let Some((before, after)) = sql.split_once("ON CONFLICT") {
            if after.ends_with("DO NOTHING") {
                sql = before.trim_end().to_owned();
            } else if after.starts_with("(organization_id,email)") {
                sql = format!(
                    "{before}ON DUPLICATE KEY UPDATE id=VALUES(id),sender=VALUES(sender),code_hash=VALUES(code_hash),expires=VALUES(expires),team_id=VALUES(team_id)"
                );
            } else if after.starts_with("(account)") {
                sql = format!("{before}ON DUPLICATE KEY UPDATE attempts=LEAST(attempts+1,9)");
            } else {
                return Err(Error::InvalidQuery);
            }
        }
        if sql.starts_with("INSERT INTO zidren_audit_log") {
            sql=sql.replace("FROM zidren_audit_log WHERE organization_id=?1","FROM (SELECT id FROM zidren_audit_log WHERE organization_id=?1 GROUP BY id) AS prior_events");
        }
    }
    Ok(sql)
}
