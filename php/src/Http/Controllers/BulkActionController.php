<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Accounts\PasswordConfirmation;
use Halogen\Action\ActionResult;
use Halogen\Eloquent\Conditions;
use Halogen\Http\ActionAnswer;
use Halogen\Http\ActionForm;
use Halogen\Http\ActionRunner;
use Halogen\Http\ActionThrottle;
use Halogen\Http\BulkActionRequest;
use Halogen\Http\Catalog;
use Halogen\Http\ListQuery;
use Halogen\Http\ListRecords;
use Halogen\Http\ListTables;
use Halogen\Http\Undos;
use Halogen\Notification;
use Halogen\PanelResources;
use Halogen\Relations\ManagedResource;
use Halogen\Resource;
use Halogen\Runs\ActionQueue;
use Halogen\Schema\Status;
use Halogen\Support\RecordKey;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\Request;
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
        if (count($keys) > $most) {
            return $this->refused('bulk_actions.too_many', ['max' => $most]);
        }
        $this->throttle->attempt($this->resource, $bound);
        if ($isQueued) {
            $this->queue->start($this->resource, $bound, $keys, $asked->input(), $this->versions($request));

            return $this->toList();
        }
        $undo = $bound->undoLog();
        $outcome = $this->runner->onSelection($this->resource, $bound, $keys, $this->form->input($this->resource, $bound, $asked->input()), $this->versions($request), $undo);
        if ($outcome instanceof ActionResult) {
            return $this->answer->of($request, $this->resource, $outcome, $undo);
        }
        ($undo === null ? $outcome->toast() : $this->undos->offer($this->resource, $outcome->toast(), $undo))?->send();

        return $this->toList();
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

    /** @return array<string> */
    private function versions(Request $request): array
    {
        $versions = $request->request->all()['versions'] ?? [];

        $sent = [];
        foreach (is_array($versions) ? $versions : [] as $key => $version) {
            // One that is no version matches none.
            $sent[(string) $key] = is_scalar($version) ? (string) $version : '';
        }

        return $sent;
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
        $query = ListRecords::matching($this->resource, ListRecords::listed($this->resource, $table, $read), $table, $read);
        $key = $query->getModel()->getRouteKeyName();
        $unticked = array_filter($except ?? [], fn (string $one): bool => Conditions::takesKey($query->getModel(), $key, $one));
        $selected = $query->whereNotIn($query->qualifyColumn($key), $unticked)
            ->orderBy($query->getModel()->getQualifiedKeyName())
            ->limit($most + 1)
            // One model at a time, as a queued run takes many.
            ->cursor();

        return array_values(iterator_to_array($selected->map(fn (Model $record): string => (string) RecordKey::of($record->getRouteKey()))));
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

        /** @var list<string> */
        return $keys;
    }
}
