const command = document.getElementById("install-command");
const platform = navigator.userAgentData?.platform || navigator.platform;
if (command && /^Win/i.test(platform)) {
  command.textContent = "irm https://zidren.org/install.ps1 | iex";
}
