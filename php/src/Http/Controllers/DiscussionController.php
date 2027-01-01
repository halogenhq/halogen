<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Assistant\AnswerLimits;
use Halogen\Assistant\AssistantAccess;
use Halogen\Discussions\DiscussionAccess;
use Halogen\Discussions\DiscussionContext;
use Halogen\Discussions\DiscussionThreads;
use Halogen\Discussions\DiscussionUsers;
use Halogen\Discussions\Mutes;
use Halogen\Discussions\Posts;
use Halogen\Http\ListQuery;
use Halogen\Http\PageResource;
use Halogen\Http\PanelValidator;
use Halogen\Http\RecordQuery;
use Halogen\PanelDefinition;
use Halogen\PanelPage;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\DiscussionPosted;
use Halogen\Schema\DiscussionThread;
use Halogen\Schema\DiscussionUser;
use Illuminate\Cache\RateLimiter;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Exceptions\ThrottleRequestsException;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Http\Response;
use Illuminate\Support\Facades\Auth;

/**
 * The discussion of a record or of a page.
 *
 * @internal
 */
final readonly class DiscussionController
{
    private const int PER_MINUTE = 30;

    // Each is asked for their access, so this bounds what one search costs.
    private const int CANDIDATES = 50;

    private const int OFFERED = 8;

    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    /** @param class-string<PanelPage|\Halogen\Resource<Model>> $class */
    public function __construct(
        private PanelDefinition $panel,
        PanelResources $resources,
        private DiscussionAccess $access,
        private DiscussionThreads $threads,
        private DiscussionUsers $users,
        private Posts $posts,
        private PanelValidator $validator,
        private AssistantAccess $assistant,
        private AnswerLimits $limits,
        // The router keeps the controller, so only what the route itself fixes is injected.
        #[RouteParameter('resource')] private string $class,
    ) {
        $this->resource = $resources->get($class);
    }

    public function index(Request $request): JsonResponse
    {
        /** @var array{before?: string|null, seen?: string|null} $query */
        $query = $this->validator->make($request->query->all(), ['before' => ['nullable', 'string', 'max:26'], 'seen' => ['nullable', 'string', 'max:26']])->validate();

        $context = $this->context($request);

        return self::answer($this->threads->page($context, $this->user(), $query['before'] ?? null, $query['seen'] ?? null, $this->mayAsk($request, $context)));
    }

    public function mentions(Request $request): JsonResponse
    {
        /** @var array{search?: string|null} $query */
        $query = $this->validator->make($request->query->all(), ['search' => ['nullable', 'string', 'max:100']])->validate();
        $context = $this->context($request);
        abort_unless($context->canPost, 403);
        $own = DiscussionUsers::keyOf($this->user());
        $found = array_filter($this->users->search(ListQuery::text($query['search'] ?? null) ?? '', self::CANDIDATES), fn (Authenticatable $user): bool => DiscussionUsers::keyOf($user) !== $own);

        return self::answer(array_map($this->threads->user(...), $this->access->readersOf($context, array_values($found), self::OFFERED)));
    }

    public function store(Request $request): JsonResponse
    {
        [$body, $mentions, $replied, $asks] = $this->input($request);
        $context = $this->context($request);
        abort_unless($context->canPost && (! $asks || $this->mayAsk($request, $context)), 403);
        $this->throttle($context);
        if ($asks) {
            $this->countQuestion($context);
        }
        $id = $this->posts->post($this->class, fn (): DiscussionContext => $this->context($request, isLocked: true), $this->user(), $replied, $body, $mentions, $asks);

        return self::answer($this->threads->posted($context, $this->user(), $id, $mentions), Response::HTTP_CREATED);
    }

    public function update(Request $request): JsonResponse
    {
        [$body, $mentions] = $this->input($request);
        $context = $this->context($request);
        $id = self::parameter($request, 'message');
        $this->posts->editable($context, $this->user(), $id);
        $this->throttle($context);
        $this->posts->edit($this->class, fn (): DiscussionContext => $this->context($request, isLocked: true), $this->user(), $id, $body, $mentions);

        return self::answer($this->threads->posted($context, $this->user(), $id, $mentions));
    }

    public function destroy(Request $request): Response
    {
        $this->posts->delete(fn (): DiscussionContext => $this->context($request, isLocked: true), $this->user(), self::parameter($request, 'message'));

        return response()->noContent()->header('Cache-Control', 'no-store');
    }

    public function mute(Request $request, Mutes $mutes): Response
    {
        $mutes->mute($this->user(), $this->mutable($request));

        return response()->noContent()->header('Cache-Control', 'no-store');
    }

    public function unmute(Request $request, Mutes $mutes): Response
    {
        $mutes->unmute($this->user(), $this->mutable($request));

        return response()->noContent()->header('Cache-Control', 'no-store');
    }

    /** Has the assistant try again to answer a question of the user's. */
    public function answerAgain(Request $request): JsonResponse
    {
        $context = $this->context($request);
        abort_unless($this->mayAsk($request, $context), 403);
        $failed = $this->posts->failed($context, $this->user(), self::parameter($request, 'message'));
        $this->throttle($context);
        $this->countQuestion($context);
        $id = $this->posts->askAgain($this->class, fn (): DiscussionContext => $this->context($request, isLocked: true), $this->user(), $failed->id);

        return self::answer($this->threads->posted($context, $this->user(), $id, []), Response::HTTP_CREATED);
    }

    /** The thread's ID. A reply to a deleted message still tells, so its thread can be muted too. */
    private function mutable(Request $request): string
    {
        $context = $this->context($request);

        return $this->panel->collaboration->keepsMutes ? $this->threads->opening($context, self::parameter($request, 'message')) : abort(404);
    }

    // One that waits for a running answer takes nothing of the user's limits.
    private function countQuestion(DiscussionContext $context): void
    {
        $this->posts->refuseWhileAnswering($context);
        $this->limits->count($this->user());
    }

    private function mayAsk(Request $request, DiscussionContext $context): bool
    {
        return $context->canPost && $context->reads !== null && $this->assistant->admits($request, $this->user());
    }

    /** What the user may do in the discussion now. One that they can't read is a 404. */
    private function context(Request $request, bool $isLocked = false): DiscussionContext
    {
        if ($this->resource instanceof PageResource) {
            return $this->access->ofPage($this->resource) ?? abort(404);
        }
        $record = RecordQuery::ofRoute($this->resource, self::parameter($request, 'record'), isInTrash: false)->lock($isLocked)->firstOrFail();

        return $this->access->ofRecord($this->resource, $record) ?? abort(404);
    }

    private static function parameter(Request $request, string $name): string
    {
        $value = $request->route($name);

        return is_string($value) ? $value : '';
    }

    /** @return array{string, list<int|string>, string|null, bool} */
    private function input(Request $request): array
    {
        /** @var array{body: string, mentions?: list<mixed>|null, parentId?: string|null, asksAssistant?: bool|int|string|null} $input */
        $input = $this->validator->make($request->only(['body', 'mentions', 'parentId', 'asksAssistant']), [
            'body' => ['required', 'string', 'max:10000'],
            'mentions' => ['nullable', 'list'],
            'parentId' => ['nullable', 'string', 'max:26'],
            'asksAssistant' => ['nullable', 'boolean'],
        ])->validate();
        $mentions = array_filter($input['mentions'] ?? [], fn (mixed $key): bool => is_int($key) || is_string($key));

        return [$input['body'], array_values($mentions), $input['parentId'] ?? null, (bool) ($input['asksAssistant'] ?? false)];
    }

    /** Posts and edits count together, for a user in the discussions of one resource. */
    private function throttle(DiscussionContext $context): void
    {
        $limiter = app(RateLimiter::class);
        $key = 'halogen-discussion:'.hash('sha256', serialize([$this->panel->guard, DiscussionUsers::keyOf($this->user()), $context->type]));
        if ($limiter->increment($key) > self::PER_MINUTE) {
            throw new ThrottleRequestsException(headers: ['Retry-After' => max(1, $limiter->availableIn($key)), 'X-RateLimit-Limit' => self::PER_MINUTE, 'X-RateLimit-Remaining' => 0]);
        }
    }

    private function user(): Authenticatable
    {
        return Auth::user() ?? abort(401);
    }

    /** @param DiscussionThread|DiscussionPosted|list<DiscussionUser> $answer */
    private static function answer(DiscussionThread|DiscussionPosted|array $answer, int $status = Response::HTTP_OK): JsonResponse
    {
        return response()->json($answer, $status)->header('Cache-Control', 'no-store');
    }
}
