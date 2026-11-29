/**
 * The Share Worker: the bindings of `handleShare` (share.ts). The payload
 * check is the `grkit-core` decoder of the site's wasm build (`pnpm wasm`
 * writes it to web/src/wasm/), so the Worker, the site, and the app read a
 * link with the same code.
 */
import { DurableObject } from 'cloudflare:workers';
import wasm from '../../../web/src/wasm/grkit_wasm_bg.wasm';
import { decodeShare, initSync } from '../../../web/src/wasm/grkit_wasm.js';
import { handleShare, type DailyCount, type Env, type Summary } from './share';

initSync({ module: wasm });

interface Bindings extends Env {
  DAILY: DurableObjectNamespace<DailyCounter>;
  DAILY_CAP: string;
}

/** The count of new links of each UTC day, in one instance, so the cap is global. */
export class DailyCounter extends DurableObject {
  async full(day: string, cap: number): Promise<boolean> {
    return ((await this.ctx.storage.get<number>(day)) ?? 0) >= cap;
  }

  async add(day: string): Promise<void> {
    await this.ctx.storage.put(day, ((await this.ctx.storage.get<number>(day)) ?? 0) + 1);
  }
}

function decode(text: string): Summary {
  const link = decodeShare(text);
  try {
    return JSON.parse(link.summary()) as Summary;
  } finally {
    link.free();
  }
}

export default {
  async fetch(request, env): Promise<Response> {
    const counter = env.DAILY.get(env.DAILY.idFromName('daily'));
    const day = new Date().toISOString().slice(0, 10);
    const cap = Number(env.DAILY_CAP);
    const daily: DailyCount = {
      full: () => counter.full(day, cap),
      add: () => counter.add(day),
    };
    return handleShare(request, env, { decode, daily });
  },
} satisfies ExportedHandler<Bindings>;
