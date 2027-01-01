import { type Assets, respond } from "./negotiation";

export default {
  fetch(request: Request, env: { ASSETS: Assets }): Promise<Response> {
    return respond(request, env.ASSETS);
  },
};
