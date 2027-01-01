import { bindings, defineConfig, defineContainer, exports } from "cf/config";
import * as entrypoint from "./src/index.ts" with { type: "cf-worker" };

// The Forge, Halogen's reference app, as one container: its binary, its public assets and views, and a SQLite
// database that the container migrates and seeds on its first start. The Worker keeps its disk in a snapshot while it
// sleeps.
const forge = defineContainer({
	name: "halogen-demo",
	schedulingPolicy: "durable-object",
	images: {
		base: { dockerfile: "./container/Dockerfile", buildContext: "../../../../.." },
	},
});

export default defineConfig({
	worker: {
		name: "halogen-demo",
		entrypoint,
		compatibilityDate: "2026-12-07",
		domains: ["demo.halogenhq.dev"],
		workersDev: false,
		// Workers Logs keep the Worker's and the container's output, the app's stderr among it, for seven days.
		observability: { enabled: true },
		env: {
			APP_KEY: bindings.secret(),
			// Groq's key, which the Worker adds to the assistant's requests and never hands to the container.
			GROQ_API_KEY: bindings.secret(),
			FORGE: bindings.durableObject({ worker: "halogen-demo", exportName: "Forge" }),
			VERSION: bindings.versionMetadata(),
		},
		exports: {
			Forge: exports.durableObject({ storage: "sqlite", container: forge }),
			Groq: exports.worker(),
			ClientDocuments: exports.worker(),
		},
	},
	containers: [forge],
});
