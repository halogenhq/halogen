<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\PasswordConfirmation;
use Halogen\Action\ActionKind;
use Halogen\Action\ActionResult;
use Halogen\Action\BoundAction;
use Halogen\Http\ActionAnswer;
use Halogen\Http\ActionDownloads;
use Halogen\Http\ActionForm;
use Halogen\Http\ActionRunner;
use Halogen\Http\ActionThrottle;
use Halogen\Http\BulkActionRequest;
use Halogen\Http\BulkOutcome;
use Halogen\Http\Catalog;
use Halogen\Http\EntityTag;
use Halogen\Http\ListQuery;
use Halogen\Http\ListRecords;
use Halogen\Http\ListTables;
use Halogen\Http\RecordVersion;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Http\Undos;
use Halogen\Notification;
use Halogen\PanelResources;
use Halogen\Records\Selection;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Runs\ActionQueue;
use Halogen\Schema\Status;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
use Inertia\Inertia;
use SensitiveParameter;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Exception\BadRequestHttpException;

/** @internal */
final readonly class BulkActionController
{
    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    public function __construct(
        private PanelResources $resources,
        private ActionRunner $runner,
        private ActionThrottle $throttle,
        private ActionAnswer $answer,
        private ActionDownloads $downloads,
        private ActionForm $form,
        private ListTables $tables,
        private Undos $undos,
        private PasswordConfirmation $confirmation,
        private ActionQueue $queue,
        #[RouteParameter('resource')] string $resource,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function __invoke(Request $request, BulkActionRequest $asked): Response
    {
        $bound = $asked->action;
        $this->confirmation->checkAction($request, $bound);
        $isQueued = $bound->own()->isQueued ?? false;
        $most = $isQueued ? ActionQueue::MAX_RECORDS : $this->resource->resolveTable()->maxSelectableRecords;
        $keys = $this->selected($request, $most);
        if ($keys === null) {
            return $this->refused('bulk_actions.stale_list');
        }
        if ($request->request->get('all') === true && $bound->isVersioned()) {
            return $this->refused('bulk_actions.requires_selection');
        }
        $versions = $this->versions($request, $bound, $keys);
        if (count($keys) > $most) {
            return $this->refused('bulk_actions.too_many', ['max' => $most]);
        }
        if (ActionDownloads::isLink($this->resource, $bound)) {
            return $this->link($bound, $keys, $asked->input(), $versions);
        }
        $this->throttle->attempt($this->resource, $bound);
        if ($isQueued) {
            $this->queue->start($this->resource, $bound, $keys, $asked->input(), $versions);

            return $this->toList();
        }
        $undo = $bound->undoLog();
        $each = BulkOutcome::of($bound);
        $outcome = $this->runner->onSelection($this->resource, $bound, $keys, $this->form->input($this->resource, $bound, $asked->input()), $versions, $undo, outcome: $each);
        if ($outcome instanceof ActionResult) {
            if (($outcome->download !== null || $outcome->revealed !== null && $outcome->notification === null) && $each->leftAny()) {
                $each->toast()->send();
            }

            return $this->answer->ran($request, $this->resource, $bound, $outcome, $undo);
        }
        ($undo === null ? $outcome->toast() : $this->undos->offer($this->resource, $outcome->toast(), $undo))?->send();

        return $this->toList();
    }

    public function download(Request $request, ResourceActions $actions, ResourceAccess $access, string $token): Response
    {
        $access->authorize($this->resource, 'viewAny');
        $pending = $this->downloads->claim($request, $this->resource, ActionKind::Bulk, $token);
        $bound = $actions->onSelection($this->resource, $pending['action']);
        abort_unless(ActionDownloads::isLink($this->resource, $bound), 404);
        $this->throttle->attempt($this->resource, $bound);
        $outcome = $this->runner->onSelection($this->resource, $bound, $pending['keys'] ?? [], $this->form->withoutPassword($this->resource, $bound, $pending['values']), $pending['versions'] ?? [], isLink: true);
        if ($outcome instanceof ActionResult || ! $outcome->leftAny()) {
            return $this->answer->file($request, $this->resource, $bound, $outcome instanceof ActionResult ? $outcome : null);
        }
        $outcome->toast()->send();

        return $this->toList();
    }

    /**
     * Sends the browser to the file of the records that the user may take, with a toast of those that it leaves out.
     *
     * @param  list<string>  $keys
     * @param  array<mixed>  $sent
     * @param  array<string>  $versions
     */
    private function link(BoundAction $bound, array $keys, #[SensitiveParameter] array $sent, array $versions): Response
    {
        $input = $this->form->input($this->resource, $bound, $sent);
        $outcome = BulkOutcome::of($bound);
        $taken = $this->runner->taken($this->resource, $bound, $keys, $input, $versions, $outcome);
        if ($taken === [] || $outcome->leftAny()) {
            $outcome->toast()->send();
        }

        return $taken === [] ? $this->toList() : Inertia::location($this->downloads->pend($this->resource, ActionKind::Bulk, [
            'action' => $bound->name,
            'values' => $this->form->kept($this->resource, $bound, $sent),
            'keys' => $taken,
            'versions' => array_intersect_key($versions, array_flip($taken)),
        ]));
    }

    private function toList(): Response
    {
        if ($this->resource instanceof ManagedResource) {
            return $this->answer->back($this->resource);
        }
        $list = $this->resources->url($this->resource, 'index');

        return parse_url(url()->previous(), PHP_URL_PATH) === parse_url($list, PHP_URL_PATH) ? redirect()->back(fallback: $list) : redirect($list);
    }

    /** @param array<string, int> $replace */
    private function refused(string $message, array $replace = []): Response
    {
        Notification::make(Catalog::current()->message($message, $replace))->status(Status::Danger)->send();

        return $this->answer->back($this->resource);
    }

    /**
     * The versions of the records as the list showed them, by key, without those that `*` takes as they are.
     *
     * @param  list<string>  $keys
     * @return array<string>
     */
    private function versions(Request $request, BoundAction $bound, array $keys): array
    {
        if (! $bound->isVersioned() || ! $this->resource->hasVersionCheck()) {
            return [];
        }
        $sent = $request->request->all()['versions'] ?? throw RecordVersion::missing();
        if (! is_array($sent)) {
            throw new BadRequestHttpException("The selection's `versions` holds a version by route key.");
        }

        // A record that it leaves out counts as changed.
        return array_filter(array_combine($keys, array_map(
            fn (string $key): ?string => is_string($sent[$key] ?? null) ? EntityTag::version($sent[$key], $key) : '',
            $keys,
        )), is_string(...));
    }

    /**
     * The route keys of the records that the user ticked, or of those that the list's query matches but the ones that
     * they unticked. One more than the limit tells that there are too many. Null where the list doesn't read the whole query.
     *
     * @return list<string>|null
     */
    private function selected(Request $request, int $most): ?array
    {
        $sent = $request->request->all();
        $keys = $this->keys($sent, 'keys');
        $except = $this->keys($sent, 'except');
        $isAll = $sent['all'] ?? null;
        if ($isAll === null && $keys !== null && $except === null) {
            return array_values(array_unique($keys));
        }
        if ($isAll !== true || $keys !== null || isset($sent['versions'])) {
            throw new BadRequestHttpException('A selection is `keys`, or `all` with an optional `except`.');
        }
        $table = $this->tables->of($this->resource);
        if (! ListQuery::readsWhole($request, $table)) {
            return null;
        }
        $read = ListQuery::read($request, $table);

        return ListRecords::keys($this->resource, $table, $read, $except ?? [], $most);
    }

    /**
     * @param  array<mixed>  $sent
     * @return list<string>|null
     */
    private function keys(array $sent, string $part): ?array
    {
        $keys = $sent[$part] ?? null;
        if ($keys === null) {
            return null;
        }
        if (! is_array($keys) || ! array_is_list($keys) || ! array_all($keys, fn (mixed $key): bool => is_string($key))) {
            throw new BadRequestHttpException("The selection's `{$part}` is a list of route keys.");
        }

        if (count($keys) > ($part === 'keys' ? Selection::MOST_KEYS : Selection::MOST_EXCEPTED)) {
            throw new BadRequestHttpException("The selection's `{$part}` names too many records.");
        }

        /** @var list<string> */
        return $keys;
    }
}
