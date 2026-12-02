export const meta = {
  name: 'halogen-phase',
  description: 'Run one Halogen roadmap phase: plan lanes, implement them in parallel worktrees, integrate, review, fix and record status',
  whenToUse: 'When the maintainer asks to run a roadmap phase, e.g. args { "phase": "P3" }, optionally { "tasks": ["T3.1"], "base": "main" }',
  phases: [
    { title: 'Plan', detail: 'read the phase spec, order open tasks into waves' },
    { title: 'Implement', detail: 'one agent per lane in its own worktree and branch' },
    { title: 'Integrate', detail: 'merge lane branches into phase/<P>, run full checks' },
    { title: 'Review', detail: 'Codex review (read-only), parsed by a thin runner' },
    { title: 'Fix', detail: 'verify each finding, fix the real ones' },
    { title: 'Record', detail: 'tick tasks in the spec and roadmap table' },
  ],
}

const P = args && args.phase
if (!P) throw new Error('Pass args: { "phase": "P3" }')
const p = P.toLowerCase()
const only = (args && args.tasks) || null
const base = (args && args.base) || 'main'

const REPO = '/Users/ngoquocdat/Workspaces/halogen'
// Each worktree keeps its own target dir: trybuild deadlocks when parallel lanes share one.
const ENV = 'export DATABASE_URL=${HALOGEN_DATABASE_URL:-postgres://ngoquocdat@127.0.0.1/halogen_demo}'
const RULES = `
Ground rules (also in AGENTS.md, which you must follow):
- Repository: ${REPO}. Before any cargo or npm command run: ${ENV}
- Never commit to main, never push, never merge into main.
- Never modify ~/Workspaces/laravel-rust (reading/copying is fine), never use port 8000 or the 'laravel' database. E2E servers use a free port >= 8001.
- Never guess laravel-rust APIs: read the docs (raw.githubusercontent.com/laravel/rust-framework/0.x/docs) or the source under ~/.cargo/registry/src.
- If packages/react changes: run npm ci (if node_modules is missing) and npm run build in packages/react, and commit crates/halogen/dist.
- In a worktree, finish with \`git switch --detach\` so the branch is free for the next agent.`

const TASK = {
  type: 'object',
  properties: {
    id: { type: 'string', description: 'Bare task id such as T1.2, no title' },
    title: { type: 'string' },
    owns: { type: 'array', items: { type: 'string' } },
    instructions: { type: 'string', description: 'The full task text from the spec, verbatim' },
    verify: { type: 'array', items: { type: 'string' } },
  },
  required: ['id', 'title', 'owns', 'instructions', 'verify'],
}
const PLAN = {
  type: 'object',
  properties: {
    specPath: { type: 'string' },
    phaseBranch: { type: 'string' },
    waves: { type: 'array', items: { type: 'array', items: TASK } },
    integrationChecks: { type: 'array', items: { type: 'string' } },
    acceptance: { type: 'string' },
    skipped: { type: 'array', items: { type: 'string' } },
    blockers: { type: 'array', items: { type: 'string' } },
  },
  required: ['specPath', 'phaseBranch', 'waves', 'integrationChecks', 'acceptance', 'skipped', 'blockers'],
}
const LANE = {
  type: 'object',
  properties: {
    task: { type: 'string' },
    branch: { type: 'string' },
    done: { type: 'boolean' },
    commits: { type: 'array', items: { type: 'string' } },
    filesChanged: { type: 'array', items: { type: 'string' } },
    checks: { type: 'array', items: { type: 'object', properties: { command: { type: 'string' }, passed: { type: 'boolean' } }, required: ['command', 'passed'] } },
    notes: { type: 'string' },
  },
  required: ['task', 'branch', 'done', 'commits', 'filesChanged', 'checks', 'notes'],
}
const INTEGRATION = {
  type: 'object',
  properties: {
    merged: { type: 'array', items: { type: 'string' } },
    notMerged: { type: 'array', items: { type: 'string' } },
    checksPassed: { type: 'boolean' },
    failures: { type: 'array', items: { type: 'string' } },
    notes: { type: 'string' },
  },
  required: ['merged', 'notMerged', 'checksPassed', 'failures', 'notes'],
}
const FINDINGS = {
  type: 'object',
  properties: {
    findings: {
      type: 'array',
      items: {
        type: 'object',
        properties: {
          file: { type: 'string' },
          line: { type: 'number' },
          severity: { type: 'string', enum: ['blocker', 'major', 'minor'] },
          problem: { type: 'string' },
          fix: { type: 'string' },
        },
        required: ['file', 'severity', 'problem', 'fix'],
      },
    },
  },
  required: ['findings'],
}

const REVIEW = {
  type: 'object',
  properties: {
    ok: { type: 'boolean' },
    error: { type: 'string' },
    findings: FINDINGS.properties.findings,
  },
  required: ['ok', 'findings'],
}

phase('Plan')
const plan = await agent(
  `Plan Halogen roadmap phase ${P}.
${RULES}
1. Find the spec: ${REPO}/docs/roadmap/phases/${p}-*.md. Read it, docs/roadmap/README.md and AGENTS.md.
2. Check the phase's "Depends on" phases are done (README status column or merged branches). If not, list blockers.
3. Ensure branch phase/${p} exists: if missing, create it from ${base} WITHOUT checking it out (git branch phase/${p} ${base}). Return phaseBranch exactly as phase/${p}. Do not change the current checkout.
4. Collect every task whose status is not done${only ? ` and whose id is in ${JSON.stringify(only)}` : ''}. Copy each task's text verbatim into "instructions", its owned files into "owns", and its verify commands (or the phase integration checks) into "verify".
5. Order tasks into waves exactly as the spec says (Wave 1, Wave 2...). Tasks in the same wave must not own the same files; if they do, move the later one to the next wave.
Return the plan. Do not implement anything.`,
  { label: `plan:${P}`, phase: 'Plan', schema: PLAN, effort: 'medium' },
)
if (!plan) return { phase: P, error: 'planning failed' }
if (plan.blockers.length) return { phase: P, blocked: plan.blockers, plan }
const total = plan.waves.reduce((n, w) => n + w.length, 0)
log(`${P}: ${total} task(s) in ${plan.waves.length} wave(s); skipped ${plan.skipped.length} already done`)
if (total === 0) return { phase: P, nothingToDo: true, skipped: plan.skipped }

const lanes = []
const integrations = []
for (let w = 0; w < plan.waves.length; w++) {
  const wave = plan.waves[w]
  phase('Implement')
  const results = await parallel(wave.map((task) => () =>
    agent(
      `Implement task ${task.id} (${task.title}) of Halogen phase ${P}.
${RULES}
You are in a fresh git worktree of the repository. First run: git switch -c ${plan.phaseBranch}-${task.id.toLowerCase()} ${plan.phaseBranch} (or git switch ${plan.phaseBranch}-${task.id.toLowerCase()} if it exists).
Read AGENTS.md and ${plan.specPath} (the whole phase, for context) before coding.
You may edit ONLY these paths: ${task.owns.join(', ')} — plus append-only lines the spec explicitly allows. If you must change anything else, stop and explain in notes instead.

Task:
${task.instructions}

When done, run these checks and fix failures until they pass (or explain why they cannot):
${task.verify.map((c) => `- ${c}`).join('\n')}
Commit with clear imperative messages on branch ${plan.phaseBranch}-${task.id.toLowerCase()}. Report done=false if acceptance criteria are not met.`,
      { label: `lane:${task.id}`, phase: 'Implement', schema: LANE, isolation: 'worktree' },
    ),
  ))
  const finished = results.filter(Boolean)
  lanes.push(...finished)
  log(`wave ${w + 1}: ${finished.filter((r) => r.done).length}/${wave.length} lanes done`)

  phase('Integrate')
  const integration = await agent(
    `Integrate wave ${w + 1} of Halogen phase ${P} into branch ${plan.phaseBranch}.
${RULES}
You are in a fresh git worktree. Run: git switch ${plan.phaseBranch}
Merge these lane branches with --no-ff, in this order. Merge a lane even if done=false when it has commits and its checks pass (it may only be blocked by file ownership); skip only lanes with no commits or failing checks, and list every gap they report:
${finished.map((r) => `- ${r.branch} (done=${r.done}): ${r.notes}`).join('\n')}
Resolve conflicts respecting each lane's owned files; append-only files keep every lane's lines.
Then rebuild crates/halogen/dist if packages/react changed, and run the integration checks:
${plan.integrationChecks.map((c) => `- ${c}`).join('\n')}
Fix integration breakage only (not new features). Commit on ${plan.phaseBranch}.`,
    { label: `integrate:${P}:w${w + 1}`, phase: 'Integrate', schema: INTEGRATION, isolation: 'worktree' },
  )
  integrations.push(integration)
  if (!integration || !integration.checksPassed) {
    log(`integration of wave ${w + 1} failed; stopping before later waves`)
    break
  }
}

phase('Review')
// Codex reviews through the official codex-plugin-cc runtime, so the review doesn't use Claude.
// A thin Claude runner only shells out and parses. A failed review stops the phase; it never counts as clean.
const CODEX = '~/.claude/plugins/marketplaces/openai-codex/plugins/codex/scripts/codex-companion.mjs'
const focus = `Halogen phase ${P}. Read AGENTS.md, ${plan.specPath.replace(REPO + '/', '')} and docs/roadmap/decisions.md. Challenge: correctness and edge cases; security (authorization on every write, input whitelisting, CSRF, mass assignment); data loss; weak or missing tests; AGENTS.md naming and layout; #[doc(hidden)] or __ framework APIs; unmet acceptance criteria: ${plan.acceptance}`
const review = await agent(
  `Run two independent Codex reviews of Halogen phase ${P} with the codex plugin runtime and return their findings. Do not review the code yourself.
1. git -C ${REPO} worktree add --detach ${REPO}/.claude/worktrees/codex-review-${p} ${plan.phaseBranch}, then cd into it.
2. Write the focus text below to a temp file outside the repo, then run both in parallel and wait for both (allow up to 45 minutes):
   node ${CODEX} review --wait --base ${base} > <out-a> 2>&1 &
   node ${CODEX} adversarial-review --wait --base ${base} "$(cat <focus-file>)" > <out-b> 2>&1 &
   wait
   Focus text: ${focus}
3. git -C ${REPO} worktree remove --force ${REPO}/.claude/worktrees/codex-review-${p}
4. Each output ends with a markdown report ("Findings:" list of "- [severity] title (file:lines)" items with details and a recommendation, or a no-findings verdict).
   Convert every finding from both reports, verbatim, dropping only exact duplicates: severity critical→blocker, high→major, medium/low→minor; line = first line number; problem = title + details; fix = recommendation.
5. Set ok=true only if BOTH commands exited 0 and produced a final report. Otherwise ok=false and put the failing command's last 20 lines in error. Never invent or judge findings.`,
  { label: `review:codex:${P}`, phase: 'Review', schema: REVIEW, model: 'haiku', effort: 'low' },
)
if (!review || !review.ok) {
  log(`codex review failed: ${review ? review.error : 'runner returned nothing'}`)
  return { phase: P, branch: plan.phaseBranch, lanes: lanes.map((r) => ({ task: r.task, done: r.done, branch: r.branch })), integrations, reviewFailed: review ? review.error : 'runner returned nothing' }
}
const confirmed = review.findings
log(`codex review: ${confirmed.length} finding(s)`)

let fix = null
if (confirmed.length) {
  phase('Fix')
  fix = await agent(
    `Fix the Codex review findings on branch ${plan.phaseBranch} of Halogen phase ${P}. Verify each finding against the code first: fix the real ones, and list any you reject with a one-line reason in notes.
${RULES}
You are in a fresh git worktree. Run: git switch ${plan.phaseBranch}
Findings:
${JSON.stringify(confirmed, null, 2)}
Then run the integration checks and commit:
${plan.integrationChecks.map((c) => `- ${c}`).join('\n')}`,
    { label: `fix:${P}`, phase: 'Fix', schema: INTEGRATION, isolation: 'worktree' },
  )
}

phase('Record')
const doneTasks = lanes.filter((r) => r.done).map((r) => r.task)
const record = await agent(
  `Record progress for Halogen phase ${P} on branch ${plan.phaseBranch}.
${RULES}
Re-run the integration checks first (with the environment above) so the status reflects reality:
${plan.integrationChecks.map((c) => `- ${c}`).join('\n')}
You are in a fresh git worktree. Run: git switch ${plan.phaseBranch}
In ${plan.specPath}: set status "done" for tasks ${JSON.stringify(doneTasks)} only if they are merged on ${plan.phaseBranch} and the latest integration checks passed; otherwise "review" or "blocked" with a one-line reason.
Set the phase's overall status (in the spec header and in docs/roadmap/README.md's phase table) to "review" if all tasks are done, else "in progress".
Commit "Record ${P} progress". Return a short plain-text summary.`,
  { label: `record:${P}`, phase: 'Record', isolation: 'worktree', effort: 'low' },
)

return {
  phase: P,
  branch: plan.phaseBranch,
  lanes: lanes.map((r) => ({ task: r.task, done: r.done, branch: r.branch, notes: r.notes })),
  integrations,
  review: { findings: confirmed },
  fix,
  record,
}
