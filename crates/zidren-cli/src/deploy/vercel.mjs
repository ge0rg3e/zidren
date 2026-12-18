import handle from "../serverless.mjs";

export default {
  fetch(request) {
    return handle(request, process.env);
  },
};
