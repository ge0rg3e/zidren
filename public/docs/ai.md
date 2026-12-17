# AI guide

## Choose a format

- [Full manual](/docs.md) includes every guide and code example in one Markdown document.
- [llms.txt](/llms.txt) lists individual Markdown URLs for selective retrieval.
- [llms-full.txt](/llms-full.txt) contains the same text as the full manual.

Open any documentation page and choose **Copy Markdown** to paste just that topic into a chat. Use the Markdown link for a raw response without HTML or JavaScript.

## Prompt for a coding assistant

```text
Build a Zidren 0.4.0 app. Read /llms.txt from this docs site
and fetch the relevant .md guides, or read the attached docs.md.
Check the installed CLI version. Use app/routes and .zidren files.
Use the Zidren expression language in the leading script block.
Place Rust loaders and actions in the adjacent server.rs.
Use api.rs for JSON endpoints and app/lib.rs for shared Rust code.
Use ctx.orm for portable models and ctx.db for local SQLite.
Choose database/orm or database/migrations to match the connection.
Use a stable key in each blocks for editable rows that can move.
Keep authorization on the server. Add migrations for schema changes.
Run zidren check, then test the route and validation in zidren dev.
Report the files changed, commands run and any untested behavior.
```

## Check generated code

Verify props, action names, form fields and loader keys against the templates. Test both direct visits and form submissions. Review generated Rust and SQL before building.
