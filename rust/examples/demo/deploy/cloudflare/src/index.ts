import { DurableObject } from "cloudflare:workers";

const PORT = 8080;
// The container sleeps after ten minutes without a request, once its disk is in a snapshot.
const SLEEP_AFTER_MS = 10 * 60 * 1000;
// Cloudflare's own stop takes no snapshot, so it comes well after the alarm's.
const INACTIVITY_TIMEOUT_MS = 60 * 60 * 1000;
// Migrating and seeding run before the server listens, so readiness can take a while.
const READY_ATTEMPTS = 300;
const FORWARDED_HEADERS = ["forwarded", "x-forwarded-for", "x-forwarded-host", "x-forwarded-port", "x-forwarded-prefix", "x-forwarded-proto"];

interface Env {
	APP_KEY: string;
	FORGE: DurableObjectNamespace<Forge>;
	VERSION: WorkerVersionMetadata;
}

// The demo's disk as it fell asleep, which starts only on the image that it was taken from.
interface Sleep {
	image: string;
	snapshot: ContainerSnapshot;
}

export class Forge extends DurableObject<Env> {
	private lastRequestAt = 0;
	private starting: Promise<void> | undefined;
	private sleeping: Promise<void> | undefined;
	private monitoring: Promise<void> | undefined;

	constructor(ctx: DurableObjectState, env: Env) {
		super(ctx, env);
		const container = ctx.container;
		if (container?.running) {
			void ctx.blockConcurrencyWhile(async () => {
				await container.setInactivityTimeout(INACTIVITY_TIMEOUT_MS);
				if ((await ctx.storage.getAlarm()) === null) await ctx.storage.setAlarm(Date.now() + SLEEP_AFTER_MS);
			});
			this.observeExit();
		}
	}

	async fetch(request: Request): Promise<Response> {
		this.lastRequestAt = Date.now();
		// The alarm reports a failed sleep and tries again; the demo is still up for this request.
		await this.sleeping?.catch(() => {});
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
		const response = await this.ctx.container!.getTcpPort(PORT).fetch(forwarded);
		// The container runs this version's image, so the version's tag, its commit, says what answered.
		const answer = new Response(response.body, response);
		answer.headers.set("x-forge-version", this.env.VERSION.tag);
		return answer;
	}

	async alarm(): Promise<void> {
		const sleepAt = this.lastRequestAt + SLEEP_AFTER_MS;
		if (Date.now() < sleepAt) {
			await this.ctx.storage.setAlarm(sleepAt);
			return;
		}
		this.sleeping = this.sleep().finally(() => {
			this.sleeping = undefined;
		});
		await this.sleeping;
	}

	private async sleep(): Promise<void> {
		const container = this.ctx.container!;
		if (!container.running) return;
		const image = await this.ctx.storage.get<string>("image");
		if (image) await this.ctx.storage.put<Sleep>("sleep", { image, snapshot: await container.snapshotContainer() });
		await container.destroy();
	}

	private async startAndWaitForPort(origin: string): Promise<void> {
		const container = this.ctx.container!;
		const { storage } = this.ctx;
		const image = container.images.base;
		// A deploy doesn't restart a running container, so one still on an older image is replaced by the current one.
		if (container.running && (await storage.get<string>("image")) !== image) await container.destroy();
		let restored: Sleep | undefined;
		if (!container.running) {
			const sleep = await storage.get<Sleep>("sleep");
			if (sleep?.image === image) restored = sleep;
			// Put back once the demo answers, so a snapshot that doesn't start isn't tried twice.
			await storage.delete("sleep");
			await storage.put("image", image);
			await storage.setAlarm(Date.now() + SLEEP_AFTER_MS);
			container.start({
				...(restored ? { containerSnapshot: restored.snapshot } : { image }),
				instance: "basic",
				enableInternet: false,
				env: {
					APP_KEY: this.env.APP_KEY,
					APP_URL: origin,
					SESSION_SECURE_COOKIE: "true",
					TRUSTED_PROXIES: "*",
					DEMO_LOGIN_EMAIL: "test@example.com",
					DEMO_LOGIN_PASSWORD: "password",
				},
			});
		}
		this.observeExit();
		await container.setInactivityTimeout(INACTIVITY_TIMEOUT_MS);

		await this.waitForPort(container);
		if (restored) await storage.put<Sleep>("sleep", restored);
	}

	private async waitForPort(container: Container): Promise<void> {
		const port = container.getTcpPort(PORT);
		for (let attempt = 0; attempt < READY_ATTEMPTS && container.running; attempt++) {
			try {
				const response = await port.fetch("http://container/up", { signal: AbortSignal.timeout(1000) });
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
