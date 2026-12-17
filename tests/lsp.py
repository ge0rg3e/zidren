"""Talk to the installed CLI using real LSP frames, without launching an editor."""
import json
import os
import subprocess
import tempfile
from pathlib import Path


def frame(message):
    payload = json.dumps({"jsonrpc": "2.0", **message}, ensure_ascii=False).encode()
    return f"Content-Length: {len(payload)}\r\n\r\n".encode() + payload


def main(root):
    page = root / "app/routes/posts/[slug]/page.zidren"
    card = root / "app/components/ui/Card.zidren"
    for path in (page, card):
        path.parent.mkdir(parents=True)
    (root / "zidren.toml").write_text('name = "editor"')
    card.write_text('<script>prop title\nprop subtitle = title</script><div>{subtitle}<slot name="actions"/></div>')
    (card.parent / "Toggle.zidren").write_text(
        "<script>prop mut checked = false\nprop label</script><input type=\"checkbox\" bind:checked />")
    api = root / "app/routes/api/quote/api.rs"
    api.parent.mkdir(parents=True)
    api.write_text("""#[derive(serde::Serialize)]
pub struct Quote { total: i64, currency: String }
pub fn call(_: &Context, seats: i64) -> Result<Quote> { todo!() }
pub fn get(_: &Context) -> Result<Vec<Quote>> { todo!() }
""")
    history = """<script>
  let history = resource("/api/quote")
</script>
{#await history}{:then rows}{#each rows as row}{row.total}{/each}{/await}"""
    quote = """<script>
  let seats = 3
  let price = server("/api/quote")
</script>
<button onclick={() => price.call(seats)}>Quote</button>
{price.data.total}
{#await price}{:then result}{result.currency}{/await}"""
    page.write_text("<p>Saved text</p>")
    uri = page.as_uri()
    if os.name == "nt":
        uri = uri.replace(":", "%3A").replace("file%3A", "file:")
    source = '<script>let mut checked = true\r\n  let name = params.slug\r\n</script>\r\n🎯ă<Card title={name}/>'
    source += '\r\n<form action={auth.reset_password}></form>\r\n{auth.mail_enabled}'
    source += '\r\n{auth.organization.name}'
    source += '\r\n{auth.organization.transfer.status}'
    source += '\r\n{name.trim().contains("z")}'
    source += '\r\n{#each ["a as b"] as item, i (item)}\r\n{i + 1} {item}\r\n{:else}{name}{/each}'
    source += '\r\n{#if false}A\r\n{:else if name.is_empty()}B{:else}C{/if}'
    source += '\r\n{#each [true] as active}\r\n<div class:active class:is-ready={active}></div>\r\n{/each}'
    source += '\r\n{#each ["A"] as title}\r\n<Card {title} />\r\n{/each}'
    source += '\r\n<Toggle label="Alerts" bind:checked />'
    source += '\r\n<Card title="Slots"><zidren:fragment slot="actions">Save</zidren:fragment></Card>'
    source += '\r\n<input type="radio" value={true} bind:group={checked} />'
    source += '\r\n<details bind:open={checked}><summary>More</summary></details>'
    source += '\r\n<input type="checkbox" bind:indeterminate={checked} />'
    source += '\r\n<input onkeydown:Enter|ctrl|preventDefault={() => checked = false} />'
    source += '\r\n<form onsubmit|preventDefault={() => checked = true}></form>'
    source = source.replace("</script>", 'let people = resource("/api/people?q={name}")</script>')
    source += '\r\n{#await people}{:then rows}{rows.len()}{:catch issue}{issue.message}{/await}'
    source += '\r\n{people.loading}\r\n<form action={stripe.checkout}></form>'
    source += '\r\n{payments.has_plan("pro")}'
    source += '\r\n{stripe.invoices.len()}'
    link_line = len(source.splitlines())
    source += '\r\n<a href="/posts/hello" prefetch="hover">Visit</a>'
    doc = {"uri": uri, "version": 1, "languageId": "zidren", "text": source}

    def request(i, method, line=3, char=5):
        return {"id": i, "method": "textDocument/" + method, "params": {
            "textDocument": {"uri": uri}, "position": {"line": line, "character": char}}}

    def change(version, value):
        return {"method": "textDocument/didChange", "params": {
            "textDocument": {"uri": uri, "version": version}, "contentChanges": [{"text": value}]}}

    email = root / "app/emails/receipt.zidren"
    email.parent.mkdir()
    mail_doc = {"uri":email.as_uri(), "version":1, "languageId":"zidren",
                "text":'<script>prop user</script>\n<zidren:mail subject="Order" />\n<p>{user.name}</p>'}
    messages = [
        {"id": 0, "method": "initialize", "params": {"capabilities": {}}},
        {"method": "initialized", "params": {}},
        {"method": "textDocument/didOpen", "params": {"textDocument": doc}},
        request(101, "completion", line=link_line, char=len('<a href="')),
        request(102, "completion", line=link_line, char=len('<a href="/posts/hello" prefetch="')),
        request(1, "hover"), request(2, "definition"), request(3, "completion", char=9),
        request(4, "documentSymbol"), request(5, "definition", char=17),
        request(6, "completion", line=1, char=20),
        request(9, "completion", line=4, char=len("<form action={auth.")),
        request(10, "completion", line=5, char=len("{auth.")),
        request(12, "completion", line=6, char=len("{auth.organization.")),
        request(13, "completion", line=7, char=len("{auth.organization.transfer.")),
        request(14, "completion", line=8, char=len("{name.trim().")),
        request(15, "hover", line=8, char=len("{name.trim().con")),
        request(16, "completion", line=10, char=1),
        request(17, "definition", line=10, char=1),
        request(18, "hover", line=10, char=1),
        request(19, "completion", line=11, char=len("{:else}{")),
        request(20, "definition", line=13, char=len("{:else if na")),
        request(21, "completion", line=15, char=len("<div ")),
        request(22, "completion", line=15, char=len("<div class:")),
        request(23, "definition", line=15, char=len("<div class:act")),
        request(24, "completion", line=18, char=len("<Card {title} ")),
        request(25, "definition", line=18, char=len("<Card {ti")),
        request(26, "completion", line=20, char=len("<Toggle ")),
        request(27, "completion", line=20, char=len('<Toggle label="Alerts" bind:')),
        request(28, "definition", line=20, char=len('<Toggle label="Alerts" bind:ch')),
        request(29, "completion", line=20, char=len('<Toggle label="Alerts" bind:checked ')),
        request(30, "hover", line=20, char=3),
        request(31, "completion", line=21, char=len('<Card title="Slots"><zidren:fragment ')),
        request(32, "completion", line=22, char=len('<input type="radio" value={true} bind:')),
        request(33, "hover", line=22, char=len('<input type="radio" value={true} bind:gr')),
        request(34, "completion", line=23, char=len('<details bind:')),
        request(35, "completion", line=23, char=len('<details ')),
        request(36, "completion", line=24, char=len('<input type="checkbox" bind:')),
        request(37, "completion", line=4, char=len('<form ')),
        request(38, "completion", line=25, char=len('<input onkeydown:')),
        request(39, "completion", line=25, char=len('<input onkeydown:Enter|ctrl|')),
        request(40, "completion", line=26, char=len('<form onsubmit|')),
        request(41, "definition", line=27, char=len("{#await people}{:then rows}{ro")),
        request(42, "completion", line=27, char=len("{#await people}{:then rows}{rows.len()}{:catch issue}{issue.")),
        request(43, "completion", line=28, char=len("{people.")),
        request(53, "completion", line=29, char=len("<form action={stripe.")),
        request(54, "completion", line=30, char=len("{payments.")),
        request(55, "completion", line=31, char=len("{stripe.")),
        change(2, "{auth.session.has_password}"),
        request(11, "completion", line=0, char=len("{auth.session.")),
        change(3, "🎯ă{oops}"), change(4, source.replace('slot="actions"', 'slot="typo"')), change(5, source),
        {"method": "textDocument/didOpen", "params": {"textDocument": {
            "uri": card.as_uri(), "version": 1, "text": "<script>prop other</script>"}}},
        {"method": "textDocument/didClose", "params": {"textDocument": {"uri": card.as_uri()}}},
        change(6, quote),
        request(44, "completion", line=5, char=len("{price.data.")),
        request(45, "completion", line=6, char=len("{#await price}{:then result}{result.")),
        request(46, "completion", line=4, char=len("<button onclick={() => price.")),
        request(48, "hover", line=4, char=len("<button onclick={() => price.ca")),
        change(7, quote.replace("seats = 3", 'seats = "three"')),
        change(8, quote.replace("price.data.total", "price.data.unknown")),
        change(9, quote),
        change(10, history),
        request(47, "completion", line=3, char=len("{#await history}{:then rows}{#each rows as row}{row.")),
        change(11, history.replace("row.total", "row.missing")),
        change(12, quote.replace("price.call(seats)", "price.")),
        request(49, "completion", line=4, char=len("<button onclick={() => price.")),
        change(13, '<script>let api = http()</script>\n<button onclick={() => api.get("/items")}>Read</button>'),
        request(50, "completion", line=1, char=len("<button onclick={() => api.")),
        change(14, '<script>let users = http("api").get()</script>\n<button onclick={() => http("api").delete()}>Delete</button>'),
        request(51, "completion", line=0, char=len('<script>let users = http("api").')),
        request(52, "completion", line=1, char=len('<button onclick={() => http("api").')),
        change(15, '<script>\nlet chat = websocket("/socket")\nlet feed = sse("/feed")\n</script>\n{chat.data}\n{feed.data}'),
        request(103, "completion", line=4, char=len("{chat.")),
        request(104, "completion", line=5, char=len("{feed.")),
        {"method": "textDocument/didClose", "params": {"textDocument": {"uri": uri}}},
        {"method":"textDocument/didOpen", "params":{"textDocument":mail_doc}},
        {"id":56, "method":"textDocument/completion", "params":{
            "textDocument":{"uri":email.as_uri()}, "position":{"line":1, "character":len("<zidren:mail ")}}},
        {"id":57, "method":"textDocument/completion", "params":{
            "textDocument":{"uri":email.as_uri()}, "position":{"line":1, "character":1}}},
        {"method": "unknown", "id": 7}, {"method": "shutdown", "id": 8}, {"method": "exit"}
    ]
    output = subprocess.run(["zidren", "lsp"], input=b"".join(map(frame, messages)),
                            stdout=subprocess.PIPE, timeout=15, check=True).stdout
    replies, diagnostics = {}, []
    while output:
        header, payload = output.split(b"\r\n\r\n", 1)
        length = int(header.split(b":", 1)[1])
        msg = json.loads(payload[:length])
        output = payload[length:]
        if "id" in msg:
            replies[msg["id"]] = msg
        elif msg["params"]["uri"] == uri:
            diagnostics.append(msg["params"])
        elif msg["params"]["uri"] == email.as_uri():
            assert not msg["params"]["diagnostics"], msg
    fields = {"data", "error", "loading", "connected"}
    assert {it["label"] for it in replies[103]["result"]} == fields | {"send"}
    assert {it["label"] for it in replies[104]["result"]} == fields
    assert {it["label"] for it in replies[56]["result"]} == {"subject","text"}
    assert "zidren:mail" in {it["label"] for it in replies[57]["result"]}
    assert replies[0]["result"]["capabilities"]["textDocumentSync"]["change"] == 1
    assert "Card(subtitle = title, title)" in replies[1]["result"]["contents"]["value"], replies
    assert "slots: actions" in replies[1]["result"]["contents"]["value"]
    assert [item["label"] for item in replies[31]["result"]] == ["slot"]
    assert "group" in {item["label"] for item in replies[32]["result"]}
    assert "checkboxes" in replies[33]["result"]["contents"]["value"]
    assert "open" in {item["label"] for item in replies[34]["result"]}
    assert "ontoggle" in {item["label"] for item in replies[35]["result"]}
    assert "indeterminate" in {item["label"] for item in replies[36]["result"]}
    assert "onreset" in {item["label"] for item in replies[37]["result"]}
    assert {"Escape", "Enter", "ArrowUp"} <= {item["label"] for item in replies[38]["result"]}
    keys = {item["label"] for item in replies[39]["result"]}
    assert {"noRepeat", "meta", "exact", "preventDefault"} <= keys and "ctrl" not in keys
    assert {item["label"] for item in replies[40]["result"]} == {"preventDefault", "stopPropagation", "self", "once"}
    assert replies[2]["result"]["uri"].endswith("/ui/Card.zidren")
    props = {item["label"]: item["detail"] for item in replies[3]["result"]}
    assert props == {"title": "Required component prop", "subtitle": "Optional component prop (default: title)"}
    assert [item["label"] for item in replies[24]["result"]] == ["subtitle"]
    assert replies[25]["result"]["range"]["start"] == {"line": 17, "character": len('{#each ["A"] as ')}
    assert [s["name"] for s in replies[4]["result"]] == ["checked", "name", "people"]
    assert replies[41]["result"]["range"]["start"] == {"line": 27, "character": len("{#await people}{:then ")}
    assert {item["label"] for item in replies[42]["result"]} == {"message", "status"}
    assert {item["label"] for item in replies[54]["result"]} == {"has_plan", "plans", "credits"}
    assert {item["label"] for item in replies[53]["result"]} == {"checkout", "portal", "cancel", "restore", "change_plan", "invoice", "invoice_pdf"}
    assert {item["label"] for item in replies[55]["result"]} == {"subscriptions", "invoices"}
    assert {item["label"] for item in replies[43]["result"]} == {
        "loading", "status", "data", "error", "load", "refresh", "invalidate"}
    assert {item["label"] for item in replies[26]["result"]} == {"label", "checked", "bind:checked"}
    assert [item["label"] for item in replies[27]["result"]] == ["checked"]
    assert replies[28]["result"]["range"]["start"] == {"line": 0, "character": len("<script>let mut ")}
    assert replies[29]["result"] == []
    assert "mut checked = false" in replies[30]["result"]["contents"]["value"]
    assert replies[5]["result"]["range"]["start"] == {"line": 1, "character": 6}
    assert replies[6]["result"][0]["label"] == "slug"
    assert {item["label"] for item in replies[14]["result"]} == {
        "trim", "is_empty", "contains", "starts_with", "ends_with", "to_uppercase", "to_lowercase",
        "len", "join", "split", "push", "remove", "reverse", "clear"}
    assert "contains(text)" in replies[15]["result"]["contents"]["value"]
    assert {"item", "i"} <= {item["label"] for item in replies[16]["result"]}
    assert replies[17]["result"]["range"]["start"] == {"line": 9, "character": len('{#each ["a as b"] as item, ')}
    assert "Zero-based" in replies[18]["result"]["contents"]["value"]
    assert not {"item", "i"} & {item["label"] for item in replies[19]["result"]}
    assert "/posts/[slug]" in {item["label"] for item in replies[101]["result"]}
    assert {"hover","none","viewport"} == {item["label"] for item in replies[102]["result"]}
    assert replies[20]["result"]["range"]["start"] == {"line": 1, "character": 6}
    assert "class:" in {item["label"] for item in replies[21]["result"]}
    assert "active" in {item["label"] for item in replies[22]["result"]}
    assert replies[23]["result"]["range"]["start"] == {"line": 14, "character": len("{#each [true] as ")}
    actions = {entry["label"] for entry in replies[9]["result"]}
    fields = {entry["label"] for entry in replies[10]["result"]}
    assert {"request_verification", "verify_email", "request_password_reset", "reset_password"} <= actions
    assert {"revoke_session", "revoke_other_sessions", "change_password"} <= actions
    assert {"create_organization", "switch_organization", "invite_member", "accept_invitation",
            "resend_invitation", "revoke_invitation", "change_member_role", "remove_member", "leave_organization",
            "create_team", "add_team_member", "remove_team_member", "delete_team"} <= actions
    assert {"organizations", "has_organization", "organization", "organization_audit_log"} <= fields
    assert {"rename_organization", "rename_team"} <= actions
    assert {"accept_pending_invitation", "decline_invitation"} <= actions
    assert "pending_invitations" in fields
    directory = {entry["label"] for entry in replies[12]["result"]}
    assert {"id", "name", "role", "active", "members", "invitations", "teams", "transfer"} <= directory
    assert {"request_ownership_transfer", "confirm_ownership_transfer", "accept_ownership_transfer",
            "cancel_ownership_transfer", "decline_ownership_transfer"} <= actions
    transfer = {entry["label"] for entry in replies[13]["result"]}
    assert {"status", "id", "owner_email", "recipient_email", "expires_at"} <= transfer
    assert {"register_passkey", "sign_in_passkey", "remove_passkey"} <= actions
    assert {"passkeys_available", "passkeys"} <= fields
    assert {"begin_two_factor", "confirm_two_factor", "regenerate_recovery_codes", "disable_two_factor"} <= actions
    assert {"two_factor_available", "two_factor_setup", "recovery_codes"} <= fields
    assert {"has_password", "two_factor_enabled"} <= {entry["label"] for entry in replies[11]["result"]}
    assert {"mail_enabled", "mail_preview", "sessions"} <= fields and not fields & actions
    assert replies[7]["error"]["code"] == -32601 and replies[8]["result"] is None
    assert [len(d["diagnostics"]) for d in diagnostics] == [0, 0, 1, 1, 0, 1, 0, 0, 1, 1, 0, 0, 1, 1, 0, 0, 0, 0], diagnostics
    assert [it["label"] for it in replies[51]["result"]] == ["get"]
    assert {it["label"] for it in replies[52]["result"]} == {"get", "post", "put", "patch", "delete"}
    assert {it["label"] for it in replies[50]["result"]} == {
        "get", "post", "put", "patch", "delete", "data", "loading", "status", "error"}
    assert "Unknown response field 'missing'" in diagnostics[12]["diagnostics"][0]["message"]
    for request_id in (44, 45, 47):
        assert {it["label"]: it["detail"] for it in replies[request_id]["result"]} == {
            "total": "integer", "currency": "String"}
    call = next(it for it in replies[46]["result"] if it["label"] == "call")
    assert call["detail"] == "call(seats: integer)" and "insertText" not in call
    assert replies[48]["result"]["contents"]["value"] == "price.call(seats: integer)"
    assert next(it for it in replies[49]["result"] if it["label"] == "call")["insertText"] == "call(seats)"
    mismatch = diagnostics[8]["diagnostics"][0]
    assert "expects integer" in mismatch["message"]
    assert mismatch["range"]["start"] == {"line": 4, "character": 23}
    assert "Unknown response field 'unknown'" in diagnostics[9]["diagnostics"][0]["message"]
    error = diagnostics[2]["diagnostics"][0]
    assert error["range"]["start"] == {"line": 0, "character": 4}, error
    assert "oops" in error["message"] and diagnostics[2]["version"] == 3
    slot_error = diagnostics[3]["diagnostics"][0]
    assert "Unknown slot 'typo'" in slot_error["message"]
    assert slot_error["range"]["start"] == {"line": 21, "character": len('<Card title="Slots"><zidren:fragment slot="')}
    assert "other" in diagnostics[5]["diagnostics"][0]["message"]
    assert page.read_text() == "<p>Saved text</p>"
    print("Zidren LSP diagnostics, UTF-16 ranges, unsaved props, definitions and completion passed.")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="zidren editor ") as directory:
        main(Path(directory))
