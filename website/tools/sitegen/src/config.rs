pub const PROVIDERS: [&str; 8] = [
    "discord", "dropbox", "github", "gitlab", "google", "linkedin", "slack", "oidc",
];
pub const STORAGE_PROVIDERS: [&str; 4] = ["local", "s3", "r2", "minio"];

pub fn groups() -> Vec<(&'static str, Vec<&'static str>)> {
    let mut auth = vec![
        "authentication",
        "authentication/email-password",
        "authentication/two-factor",
        "authentication/passkeys",
        "authentication/organizations",
        "sessions",
    ];
    auth.extend(PROVIDERS.iter().map(|id| auth_slug(id)));

    let mut storage = vec!["storage"];
    storage.extend(STORAGE_PROVIDERS.iter().map(|id| storage_slug(id)));

    vec![
        (
            "Getting started",
            vec![
                "introduction",
                "features",
                "installation",
                "editors",
                "configuration",
                "development",
            ],
        ),
        (
            "Building your app",
            vec![
                "pages", "seo", "routing", "components", "styles", "state", "stores", "navigation",
            ],
        ),
        (
            "Backend",
            vec![
                "requests", "handlers", "api", "realtime", "middleware", "context", "database", "orm", "cache",
                "mail", "jobs", "scheduler",
            ],
        ),
        ("Authentication", auth),
        ("Payments", vec!["payments", "payments/stripe"]),
        ("Storage", storage),
        ("Deploy", vec!["deployment", "deployment/docker", "deployment/native", "deployment/static"]),
        ("Serverless deploy", vec!["serverless", "serverless/vercel", "serverless/cloudflare"]),
        ("Reference", vec!["cli", "ai"]),
    ]
}

pub fn auth_slug(id: &str) -> &'static str {
    match id {
        "discord" => "authentication/discord",
        "dropbox" => "authentication/dropbox",
        "github" => "authentication/github",
        "gitlab" => "authentication/gitlab",
        "google" => "authentication/google",
        "linkedin" => "authentication/linkedin",
        "slack" => "authentication/slack",
        "oidc" => "authentication/oidc",
        _ => "authentication",
    }
}

pub fn storage_slug(id: &str) -> &'static str {
    match id {
        "local" => "storage/local",
        "s3" => "storage/s3",
        "r2" => "storage/r2",
        "minio" => "storage/minio",
        _ => "storage",
    }
}

pub fn description(slug: &str, title: &str, group: &str) -> String {
    let text = match slug {
        "realtime" => "Connect WebSockets, broadcast server-sent events and stream HTML responses from a Zidren application.",
        "serverless" => "Compare Cloudflare Workers and Vercel for public pages, Rust APIs and Neon. Check which features require a native server.",
        "serverless/cloudflare" => "Deploy Zidren to Cloudflare Workers with GitHub Actions or Wrangler. Configure an account token, Neon secrets, email auth and dynamic Rust API routes.",
        "serverless/vercel" => "Build Zidren on GitHub Actions and deploy the prebuilt output to Vercel. Configure secrets, render dynamic pages and reuse cached Rust executables.",
        "storage/local" => "Save private uploads on local disk, choose a persistent directory and verify file access.",
        "storage/s3" => "Configure a private Amazon S3 bucket and upload documents with Zidren server credentials.",
        "storage/r2" => "Connect Cloudflare R2 using an S3 API token and store resized images with Zidren.",
        "storage/minio" => "Connect a MinIO bucket, configure the S3 API endpoint and verify uploads from a Zidren app.",
        "mail" => "Create email templates with dynamic props, preview messages locally and send through SMTP from Rust handlers and jobs.",
        "cache" => "Choose memory, Redis or SQL for expiring JSON values, jobs and schedules. Run HTTP handlers without a database.",
        "scheduler" => "Run recurring Rust jobs at fixed intervals or daily and weekly UTC times, and inspect upcoming runs.",
        "jobs" => "Dispatch background jobs in Rust, delay execution, retry failures and follow live status from a Zidren page.",
        "storage" => "Upload private files, resize images and issue temporary links with local disk, Amazon S3, Cloudflare R2 or MinIO.",
        "payments" => "Choose a payment provider and manage checkout, recurring billing and verified payments in Zidren.",
        "payments/stripe" => "Configure Stripe Checkout, customer billing, subscriptions and signed webhooks with Zidren forms and Rust.",
        "authentication" => "Use authentication directly in Zidren pages and Rust handlers.",
        "authentication/passkeys" => "Register, use and revoke WebAuthn passkeys with built-in forms and Rust handlers.",
        "authentication/organizations" => "Switch organizations, invite members, manage teams and protect data in Rust actions.",
        "authentication/two-factor" => "Pair an authenticator app with a QR code and manage single-use recovery codes.",
        "authentication/email-password" => "Register, sign in and end a session with email and password using built-in forms and Rust handlers.",
        "authentication/oidc" => "Add a custom identity provider with OpenID Connect discovery, PKCE and UserInfo.",
        "features" => "Find working Zidren features by task, from reactive components and routing to databases and deployment.",
        "configuration" => "Configure zidren.toml, ports, rendering, database URLs, storage and server environment variables.",
        "development" => "Use live updates, diagnose compiler errors and verify an application before release.",
        "context" => "Look up route data, session methods, SQLite, ORM and response helpers on the Rust Context.",
        "introduction" => "Build full-stack Rust apps and choose server, client or hybrid rendering for each page.",
        "installation" => "Install the Zidren CLI, create your first Rust app and try a reactive counter.",
        "editors" => "Set up the Zidren language server, diagnostics and completion in Zed, VS Code or another editor.",
        "seo" => "Configure canonical URLs, Open Graph, Twitter Cards, sitemap.xml and robots.txt for server-rendered and static pages.",
        "pages" => "Write a .zidren page, choose a rendering mode and set the page title, description and Markdown link.",
        "routing" => "Map URLs to pages, share layouts and load local scripts once per document.",
        "components" => "Create reusable single-file components with props, slots and scoped styles.",
        "styles" => "Style components with scoped CSS and share rules through layouts.",
        "stores" => "Share values between pages and components, run reactive effects and handle mount and cleanup.",
        "requests" => "Use the HTTP client for local and external APIs, load reactive data and call typed Rust functions.",
        "middleware" => "Check permissions and limit requests to pages and JSON handlers with app/middleware.rs.",
        "state" => "Bind form controls and keep draft edits with the correct row using keyed lists.",
        "navigation" => "Use client navigation, share URL filters and read repeated query parameters.",
        "handlers" => "Handle forms in Rust, validate submissions, redirect after saving and show one-time notices.",
        "api" => "Build JSON endpoints with api.rs, typed request bodies, session cookies and CSRF protection.",
        "orm" => "Query SQLite, PostgreSQL, MySQL and MariaDB with Rust models, migrations and verified TLS connections.",
        "database" => "Create SQLite migrations and query the database from Rust handlers.",
        "sessions" => "Manage sessions, sign-in, email verification and password recovery in Zidren Studio.",
        "deployment" => "Choose a deployment target and configure production assets, storage, workers and graceful shutdown.",
        "deployment/docker" => "Build a Linux container image, mount persistent storage and run database migrations in Docker.",
        "deployment/native" => "Build and run a native Zidren executable, apply migrations and restore the previous release.",
        "deployment/static" => "Export a static site, discover dynamic paths and preview HTML and assets before publishing.",
        "cli" => "Find Zidren commands for generating, checking, running and building projects.",
        "ai" => "Get the full manual or individual documentation pages in Markdown for AI tools.",
        _ => "",
    };
    if !text.is_empty() {
        return text.to_string();
    }
    if group == "Authentication" {
        format!(
            "Set up {title} sign-in, register the redirect URL and use Zidren pages and Rust handlers."
        )
    } else {
        format!("{title} in the Zidren framework.")
    }
}
