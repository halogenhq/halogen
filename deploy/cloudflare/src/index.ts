import { DurableObject } from "cloudflare:workers";

const PORT = 8080;
// The container sleeps after ten minutes without a request; the next one starts a fresh, freshly seeded demo.
const INACTIVITY_TIMEOUT_MS = 10 * 60 * 1000;
// A demo in steady use never sleeps, so it is also reset an hour after it starts, for the next visitors.
const RESET_INTERVAL_MS = 60 * 60 * 1000;
// Migrating and seeding run before the server listens, so readiness can take a while.
const READY_ATTEMPTS = 300;
const FORWARDED_HEADERS = ["forwarded", "x-forwarded-for", "x-forwarded-host", "x-forwarded-port", "x-forwarded-prefix", "x-forwarded-proto"];

interface Env {
	APP_KEY: string;
	FORGE: DurableObjectNamespace<Forge>;
}

export class Forge extends DurableObject<Env> {
	private starting: Promise<void> | undefined;
	private monitoring: Promise<void> | undefined;

	constructor(ctx: DurableObjectState, env: Env) {
		super(ctx, env);
		const container = ctx.container;
		if (container?.running) {
			void ctx.blockConcurrencyWhile(async () => {
				await container.setInactivityTimeout(INACTIVITY_TIMEOUT_MS);
				if ((await ctx.storage.getAlarm()) === null) await ctx.storage.setAlarm(Date.now() + RESET_INTERVAL_MS);
			});
			this.observeExit();
		}
	}

	async fetch(request: Request): Promise<Response> {
		const origin = new URL(request.url).origin;
		this.starting ??= this.startAndWaitForPort(origin).finally(() => {
			this.starting = undefined;
		});
		await this.starting;

		// The request reaches the container over HTTP, so the Worker, the app's only trusted proxy, tells it the
		// visitor's scheme and address, and drops any forwarded headers the visitor sent.
		const url = new URL(request.url);
		url.protocol = "http:";
		const forwarded = new Request(url, request);
		for (const header of FORWARDED_HEADERS) forwarded.headers.delete(header);
		forwarded.headers.set("x-forwarded-proto", "https");
		const visitor = request.headers.get("cf-connecting-ip");
		if (visitor) forwarded.headers.set("x-forwarded-for", visitor);
		return this.ctx.container!.getTcpPort(PORT).fetch(forwarded);
	}

	// The next request starts a fresh, freshly seeded demo.
	async alarm(): Promise<void> {
		const container = this.ctx.container!;
		if (container.running) await container.destroy();
	}

	private async startAndWaitForPort(origin: string): Promise<void> {
		const container = this.ctx.container!;
		// A deploy doesn't restart a running container, so one still on an older image is replaced by the current one.
		const image = container.images.base;
		const info = await container.inspect();
		if (info && info.image !== "" && info.image !== image) {
			await container.destroy();
		}
		if (!container.running) {
			container.start({
				image,
				instance: "basic",
				enableInternet: false,
				env: {
					APP_KEY: this.env.APP_KEY,
					APP_URL: origin,
					SESSION_SECURE_COOKIE: "true",
					TRUSTED_PROXIES: "*",
					DEMO_LOGIN_EMAIL: "test@example.com",
					DEMO_LOGIN_PASSWORD: "password",
					DEMO_NOTICE:
						"Everyone signs in with this account, so others see your changes. The data resets every hour.",
				},
			});
			await this.ctx.storage.setAlarm(Date.now() + RESET_INTERVAL_MS);
		}
		this.observeExit();
		await container.setInactivityTimeout(INACTIVITY_TIMEOUT_MS);

		const port = container.getTcpPort(PORT);
		for (let attempt = 0; attempt < READY_ATTEMPTS; attempt++) {
			try {
				const response = await port.fetch("http://container/admin/login", { signal: AbortSignal.timeout(1000) });
				await response.body?.cancel();
				return;
			} catch {
				// Not listening yet: the container is still migrating and seeding.
			}
			await scheduler.wait(500);
		}
		throw new Error(`The demo did not start listening on port ${PORT}`);
	}

	private observeExit(): void {
		if (this.monitoring) return;
		this.monitoring = this.ctx
			.container!.monitor()
			.then(() => console.log("The demo's container exited"))
			.catch((error: unknown) => console.error("The demo's container failed:", error))
			.finally(() => {
				this.monitoring = undefined;
			});
		this.ctx.waitUntil(this.monitoring);
	}
}

export default {
	async fetch(request: Request, env: Env): Promise<Response> {
		// The Forge is its panel, so its home is the panel's.
		const url = new URL(request.url);
		if (url.pathname === "/") return Response.redirect(new URL("/admin", url), 302);
		// One instance per host serves every visitor, so they all see the same demo, and the app's URL is that host's.
		return env.FORGE.getByName(url.host).fetch(request);
	},
} satisfies ExportedHandler<Env>;
