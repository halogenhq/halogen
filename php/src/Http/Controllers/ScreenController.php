<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Assistant\AssistantAccess;
use Halogen\Assistant\Conversations;
use Halogen\Assistant\Toolboxes;
use Halogen\Discussions\DiscussionThreads;
use Halogen\Discussions\DiscussionUsers;
use Halogen\Http\Catalog;
use Halogen\Http\Failure;
use Halogen\Notification;
use Halogen\PanelResources;
use Halogen\Schema\Absent;
use Halogen\Schema\PageComponent;
use Halogen\Schema\SavedScreen;
use Halogen\Schema\Status;
use Halogen\Screens\SavedScreens;
use Halogen\Screens\StoredScreen;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Validator;
use Illuminate\Validation\ValidationException;
use Inertia\Inertia;
use Inertia\Response;

/**
 * The saved screens, each read again as whoever opens it.
 *
 * @internal
 */
final readonly class ScreenController
{
    public function __construct(
        private SavedScreens $screens,
        private Toolboxes $toolboxes,
        private Conversations $conversations,
        private AssistantAccess $access,
        private PanelResources $resources,
        private DiscussionThreads $names,
        private DiscussionUsers $users,
    ) {}

    public function index(Request $request): Response
    {
        $this->admit($request);

        return Inertia::render(PageComponent::ScreensIndex->value, ['screens' => $this->toSchema($this->screens->all())]);
    }

    public function show(Request $request, string $screen): Response
    {
        $this->admit($request);
        $found = $this->screens->find($screen);
        $url = $this->url($found);

        return Inertia::render(PageComponent::ScreensShow->value, [
            'view' => $this->toolboxes->of(Auth::user())->screens()->read($found->screen)->view($url, fn (int $part): string => "{$url}/{$part}", $found->title),
            'saved' => $this->toSchema([$found])[0],
        ]);
    }

    /** The data of one part. A part with a fault, which the page shows as a notice, has none. */
    public function part(Request $request, string $screen, string $part): JsonResponse
    {
        $this->admit($request);

        return $this->toolboxes->of(Auth::user())->screens()->answer($this->screens->find($screen)->screen, (int) $part, $request);
    }

    /** Keeps a call's screen, or a copy of one that the user may open, as theirs alone. */
    public function store(Request $request): RedirectResponse
    {
        $this->admit($request);
        $sent = $this->sent($request, ['source' => ['array'], 'copy' => ['string', 'max:26']]);
        $copy = Arr::get($sent, 'copy');
        if (is_string($copy) === isset($sent['source'])) {
            throw ValidationException::withMessages(['source' => 'Save a call\'s screen, or copy a saved one, not both.']);
        }
        [$title, $screen] = is_string($copy) ? [($original = $this->screens->find($copy))->title, $original->screen] : ['', $this->called($request, $sent)];
        $title = $title === '' ? Arr::string($screen, 'title') : $title;
        $saved = $this->screens->create(is_string($sent['title'] ?? null) ? $sent['title'] : $title, $screen);

        return $this->done('screens.saved', $this->url($saved), 302);
    }

    public function update(Request $request, string $screen): RedirectResponse
    {
        $this->admit($request);
        $found = $this->screens->own($screen);
        $sent = $this->sent($request, ['shared' => ['boolean:strict'], 'pinned' => ['boolean:strict'], 'source' => ['array']]);
        // What the team sees changes only by who may share. Withdrawing a screen takes nothing.
        abort_if(($sent['shared'] ?? $found->shared) === true && ! $this->access->sharesScreens(), 403);
        $isReplaced = isset($sent['source']);
        $found->update([...array_intersect_key($sent, ['title' => true, 'shared' => true, 'pinned' => true]), ...($isReplaced ? ['screen' => $this->called($request, $sent)] : [])]);

        return $this->done($isReplaced ? 'screens.replaced' : 'screens.saved', $this->url($found), 303);
    }

    public function destroy(Request $request, string $screen): RedirectResponse
    {
        $this->admit($request);
        $this->screens->own($screen)->delete();

        return $this->done('screens.deleted', $this->resources->route('screens.index'), 303);
    }

    private function admit(Request $request): void
    {
        Failure::keepsStatus($request);
        abort_unless($this->access->opensScreens($request), 404);
    }

    /**
     * @param  array<string, list<string>>  $rules
     * @return array<string, mixed>
     */
    private function sent(Request $request, array $rules): array
    {
        $sent = $request->request->all();
        $title = $sent['title'] ?? null;

        /** @var array<string, mixed> */
        return Validator::make([...$sent, ...(is_string($title) ? ['title' => trim($title)] : [])], [
            ...$rules,
            'title' => ['sometimes', 'required', 'string', 'max:120'],
            'source.conversationId' => ['required_with:source', 'string', 'max:26'],
            'source.toolCallId' => ['required_with:source', 'string', 'max:255'],
        ])->validate();
    }

    /**
     * What a call of the user's own conversation showed.
     *
     * @param  array<string, mixed>  $sent
     * @return array<string, mixed>
     */
    private function called(Request $request, array $sent): array
    {
        $user = Auth::user();
        abort_unless($user !== null && $this->access->admits($request, $user), 404);

        return $this->conversations->screen($this->conversations->find(Arr::string($sent, 'source.conversationId')), Arr::string($sent, 'source.toolCallId'));
    }

    private function url(StoredScreen $screen): string
    {
        return $this->resources->route('screens.show', ['screen' => $screen->id]);
    }

    /**
     * @param  list<StoredScreen>  $screens
     * @return list<SavedScreen>
     */
    private function toSchema(array $screens): array
    {
        $others = array_filter($screens, fn (StoredScreen $screen): bool => ! SavedScreens::isOwn($screen));
        $owners = $others === [] ? [] : $this->users->find(array_values(array_unique(array_map(fn (StoredScreen $screen): int|string => $screen->user_id, $others))));
        $named = array_combine(array_map(DiscussionUsers::keyOf(...), $owners), array_map(fn (Authenticatable $owner) => $this->names->user($owner), $owners));

        return array_map(function (StoredScreen $screen) use ($named): SavedScreen {
            $description = $screen->screen['description'] ?? null;
            $isOwn = SavedScreens::isOwn($screen);

            return new SavedScreen(
                $screen->id,
                $screen->title,
                $screen->updated_at->toImmutable()->utc()->toIso8601ZuluString(),
                $this->url($screen),
                description: is_string($description) ? $description : Absent::Property,
                isOwn: $isOwn ?: Absent::Property,
                owner: $isOwn ? Absent::Property : $named[(string) $screen->user_id] ?? Absent::Property,
                pinned: $screen->pinned ?: Absent::Property,
                shared: $screen->shared ?: Absent::Property,
            );
        }, $screens);
    }

    private function done(string $message, string $to, int $status): RedirectResponse
    {
        Notification::make(Catalog::current()->message($message))->status(Status::Success)->send();

        return redirect()->to($to, $status);
    }
}
