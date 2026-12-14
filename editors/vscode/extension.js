const vscode = require("vscode");
const { LanguageClient } = require("vscode-languageclient/node");

let client;
exports.activate = async context => {
  const watcher = vscode.workspace.createFileSystemWatcher("**/app/components/**/*.zidren");
  const apiWatcher = vscode.workspace.createFileSystemWatcher("**/app/routes/**/api.rs");
  context.subscriptions.push(watcher, apiWatcher);
  client = new LanguageClient("zidren", "Zidren", {
    command: "zidren",
    args: ["lsp"]
  }, {
    documentSelector: [{ language: "zidren", scheme: "file" }],
    synchronize: { fileEvents: [watcher, apiWatcher] }
  });
  try {
    await client.start();
  } catch (error) {
    vscode.window.showErrorMessage("Could not start zidren lsp. Check the CLI version and PATH. " + error.message);
  }
};
exports.deactivate = () => client?.stop();
