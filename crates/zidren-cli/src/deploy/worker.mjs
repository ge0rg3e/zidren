import handle from "./serverless.mjs";

export default {
  fetch(request, env) {
    const { pathname } = new URL(request.url);
    if (pathname === "/api" || pathname.startsWith("/api/")) {
      return handle(request, env);
    }
    return env.ASSETS.fetch(request);
  },
};
