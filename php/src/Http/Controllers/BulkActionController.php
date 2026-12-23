<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Action\ActionResult;
use Halogen\Action\BoundAction;
use Halogen\Action\Input;
use Halogen\Eloquent\Conditions;
use Halogen\Http\ActionAnswer;
use Halogen\Http\ActionRunner;
use Halogen\Http\ActionSchema;
use Halogen\Http\ActionThrottle;
use Halogen\Http\Catalog;
use Halogen\Http\Failure;
use Halogen\Http\ListQuery;
use Halogen\Http\ListRecords;
use Halogen\Http\ListTables;
use Halogen\Http\Precognition;
use Halogen\Http\RecordForm;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceActions;
use Halogen\Notification;
use Halogen\PanelResources;
use Halogen\Resource;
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
        private ResourceAccess $access,
        private ResourceActions $actions,
        private ActionSchema $schema,
        private ActionRunner $runner,
        private ActionThrottle $throttle,
        private ActionAnswer $answer,
        private RecordForm $form,
        private ListTables $tables,
        #[RouteParameter('resource')] string $resource,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function __invoke(Request $request, string $action): Response
    {
        Failure::keepsStatus($request);
        // The toast names records, whichever way they were selected.
        $this->access->authorize($this->resource, 'viewAny');
        $bound = $this->actions->onSelection($this->resource, $action);
        $keys = $this->selected($request);
        if ($request->isAttemptingPrecognition()) {
            $this->input($request, $bound);

            return Precognition::passed();
        }
        if ($request->request->get('all') === true && $bound->isVersioned()) {
            return $this->refused('bulk_actions.requires_selection');
        }
        $most = $this->resource->resolveTable()->maxSelectableRecords;
        if (count($keys) > $most) {
            return $this->refused('bulk_actions.too_many', ['max' => $most]);
        }
        $this->throttle->attempt($this->resource, $bound);
        $outcome = $this->runner->onSelection($this->resource, $bound, $keys, $this->input($request, $bound), $this->versions($request));
        if ($outcome instanceof ActionResult) {
            return $this->answer->of($request, $this->resource, $outcome);
        }
        $outcome->toast()->send();
        $list = $this->resources->url($this->resource, 'index');

        return parse_url(url()->previous(), PHP_URL_PATH) === parse_url($list, PHP_URL_PATH) ? redirect()->back(fallback: $list) : redirect($list);
    }

    /** @param array<string, int> $replace */
    private function refused(string $message, array $replace = []): Response
    {
        Notification::make(Catalog::current()->message($message, $replace))->status(Status::Danger)->send();

        return $this->answer->back($this->resource);
    }

    private function input(Request $request, BoundAction $action): Input
    {
        $sent = $request->request->all()['input'] ?? [];

        return $action->input($this->form->check($this->resource, $this->schema->fields($this->resource, $action), is_array($sent) ? $sent : []));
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
     * they unticked. One more than the limit tells that there are too many.
     *
     * @return list<string>
     */
    private function selected(Request $request): array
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
        $query = ListRecords::matching($this->resource, $this->resource->scopedQuery(), $table, ListQuery::read($request, $table));
        $key = $query->getModel()->getRouteKeyName();
        $unticked = array_filter($except ?? [], fn (string $one): bool => Conditions::takesKey($query->getModel(), $key, $one));
        $selected = $query->whereNotIn($query->qualifyColumn($key), $unticked)
            ->orderBy($query->getModel()->getQualifiedKeyName())
            ->limit($table->declared->maxSelectableRecords + 1)
            ->get();

        return array_values($selected->map(fn (Model $record): string => (string) RecordKey::of($record->getRouteKey()))->all());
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
