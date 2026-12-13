const vscode = require("vscode");
const { LanguageClient } = require("vscode-languageclient/node");

let client;
exports.activate = async context => {
  const watcher = vscode.workspace.createFileSystemWatcher("**/app/components/**/*.zidren");
  context.subscriptions.push(watcher);
  client = new LanguageClient("zidren", "Zidren", {
    command: "zidren",
    args: ["lsp"]
  }, {
    documentSelector: [{ language: "zidren", scheme: "file" }],
    synchronize: { fileEvents: watcher }
  });
  try {
    await client.start();
  } catch (error) {
    vscode.window.showErrorMessage("Could not start zidren lsp. Check the CLI version and PATH. " + error.message);
  }
};
exports.deactivate = () => client?.stop();
