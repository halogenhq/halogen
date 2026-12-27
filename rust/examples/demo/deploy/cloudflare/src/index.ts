import { DurableObject, WorkerEntrypoint } from "cloudflare:workers";

const PORT = 8080;
// The container sleeps after ten minutes without a request, once its disk is in a snapshot.
const SLEEP_AFTER_MS = 10 * 60 * 1000;
// Cloudflare's own stop takes no snapshot, so it comes well after the alarm's.
const INACTIVITY_TIMEOUT_MS = 60 * 60 * 1000;
// Migrating and seeding run before the server listens, so readiness can take a while.
const READY_ATTEMPTS = 300;
const FORWARDED_HEADERS = ["forwarded", "x-forwarded-for", "x-forwarded-host", "x-forwarded-port", "x-forwarded-prefix", "x-forwarded-proto"];
// The assistant's model, on Groq's OpenAI-compatible API, which the container reaches through the Worker alone.
const GROQ_HOST = "api.groq.com";
const GROQ_CHAT = "/openai/v1/chat/completions";
const GROQ_MODEL = "openai/gpt-oss-120b";
// The documents that describe the AI clients which connect to the panel, by client ID. The panel reads a client's own
// before it asks the user to let the client in.
const CLIENT_DOCUMENTS = [
	"https://claude.ai/oauth/mcp-oauth-client-metadata",
	"https://claude.ai/oauth/claude-code-client-metadata",
	"https://vscode.dev/oauth/client-metadata.json",
];

interface Env {
	APP_KEY: string;
	GROQ_API_KEY: string;
	FORGE: DurableObjectNamespace<Forge>;
	VERSION: WorkerVersionMetadata;
}

// The token that the container's assistant sends in place of Groq's key, new at each start of the container.
interface GroqProps {
	token: string;
}

// The container has no internet of its own. Its assistant posts to Groq over HTTP, which reaches this entrypoint, and the Worker
// sends the chat on over HTTPS with Groq's key, which the container never holds. Anything else is refused, and so is a
// request without the token of the container's start, such as one that a visitor points a URL field at.
export class Groq extends WorkerEntrypoint<Env, GroqProps> {
	fetch(request: Request): Promise<Response> | Response {
		const url = new URL(request.url);
		const isChat = url.hostname === GROQ_HOST && url.pathname === GROQ_CHAT && request.method === "POST";
		if (!isChat || request.headers.get("authorization") !== `Bearer ${this.ctx.props.token}`) {
			return new Response("Forbidden", { status: 403 });
		}
		url.protocol = "https:";
		const chat = new Request(url, request);
		chat.headers.set("authorization", `Bearer ${this.env.GROQ_API_KEY}`);
		return fetch(chat, { redirect: "manual" });
	}
}

// The container reads the documents above over HTTPS, and nothing else at their hosts.
export class ClientDocuments extends WorkerEntrypoint<Env> {
	fetch(request: Request): Promise<Response> | Response {
		if (request.method !== "GET" || !CLIENT_DOCUMENTS.includes(request.url)) return new Response("Forbidden", { status: 403 });
		return fetch(request, { redirect: "manual" });
	}
}

// Visitors share the demo's accounts and read each other's logins in its activity log, so the application gets an
// address of the documentation range in place of a visitor's own, the same each time for its rate limits.
async function standInFor(address: string, secret: string): Promise<string> {
	const encoder = new TextEncoder();
	const key = await crypto.subtle.importKey("raw", encoder.encode(secret), { name: "HMAC", hash: "SHA-256" }, false, ["sign"]);
	const digest = await crypto.subtle.sign("HMAC", key, encoder.encode(address));
	const groups = Array.from(new Uint16Array(digest, 0, 6), (group) => group.toString(16));
	return `2001:db8:${groups.join(":")}`;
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
		// visitor's scheme and a stand-in for the address, and drops any forwarded headers the visitor sent.
		const url = new URL(request.url);
		url.protocol = "http:";
		const forwarded = new Request(url, request);
		for (const header of FORWARDED_HEADERS) forwarded.headers.delete(header);
		forwarded.headers.set("x-forwarded-proto", "https");
		const visitor = request.headers.get("cf-connecting-ip");
		if (visitor) forwarded.headers.set("x-forwarded-for", await standInFor(visitor, this.env.APP_KEY));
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
			const assistant = await this.assistant(container);
			for (const host of new Set(CLIENT_DOCUMENTS.map((document) => new URL(document).hostname))) {
				await container.interceptOutboundHttps(host, this.ctx.exports.ClientDocuments);
			}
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
					...assistant,
				},
			});
		}
		this.observeExit();
		await container.setInactivityTimeout(INACTIVITY_TIMEOUT_MS);

		await this.waitForPort(container);
		if (restored) await storage.put<Sleep>("sleep", restored);
	}

	// The assistant's provider, Groq through the Worker, once the deployment has its key. Without one, The Forge's
	// script answers.
	private async assistant(container: Container): Promise<Record<string, string>> {
		if (!this.env.GROQ_API_KEY) return {};
		const token = crypto.randomUUID();
		await container.interceptOutboundHttp(GROQ_HOST, this.ctx.exports.Groq({ props: { token } }));
		return {
			AI_PROVIDER: "ollama",
			OLLAMA_URL: `http://${GROQ_HOST}/openai/v1`,
			OLLAMA_MODEL: GROQ_MODEL,
			OLLAMA_API_KEY: token,
		};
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
