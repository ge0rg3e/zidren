const events = new EventSource("/feed");
events.onmessage = event => document.querySelector("output").textContent = event.data;
const socket = new WebSocket("/socket");
const button = document.querySelector("button");
socket.onopen = () => button.disabled = false;
socket.onclose = () => button.disabled = true;
document.querySelector("form").onsubmit = event => {
  event.preventDefault();
  socket.send(document.querySelector("input").value);
};