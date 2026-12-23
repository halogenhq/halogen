<?php

declare(strict_types=1);

namespace Halogen\Http\Controllers;

use Halogen\Eloquent\Conditions;
use Halogen\Http\BulkOutcome;
use Halogen\Http\Catalog;
use Halogen\Http\ListQuery;
use Halogen\Http\ListRecords;
use Halogen\Http\ListTables;
use Halogen\Http\RecordQuery;
use Halogen\Http\RecordValues;
use Halogen\Http\RecordWriter;
use Halogen\Http\ResourceAccess;
use Halogen\Http\ResourceSchema;
use Halogen\Notification;
use Halogen\PanelResources;
use Halogen\Resource;
use Halogen\Schema\Outcome;
use Halogen\Schema\Status;
use Halogen\Support\RecordKey;
use Illuminate\Auth\Access\AuthorizationException;
use Illuminate\Container\Attributes\RouteParameter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\ModelNotFoundException;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;
use Symfony\Component\HttpKernel\Exception\BadRequestHttpException;
use Symfony\Component\HttpKernel\Exception\HttpExceptionInterface;
use Throwable;

/**
 * Deletes a selection, each record in a transaction of its own, so that one that stays keeps none of the others.
 *
 * @internal
 */
final readonly class BulkActionController
{
    /** @var \Halogen\Resource<Model> */
    private Resource $resource;

    public function __construct(
        private PanelResources $resources,
        private ResourceAccess $access,
        private RecordWriter $writer,
        private RecordValues $values,
        private ListTables $tables,
        #[RouteParameter('resource')] string $resource,
    ) {
        $this->resource = $resources->get($resource);
    }

    public function __invoke(Request $request, string $action): Response
    {
        $this->access->authorize($this->resource, 'viewAny');
        abort_unless($action === 'delete', 404);
        $keys = $this->selected($request);
        if ($request->isAttemptingPrecognition()) {
            return response()->noContent(headers: ['Precognition' => 'true', 'Precognition-Success' => 'true']);
        }
        if (count($keys) > ResourceSchema::MAX_SELECTED) {
            Notification::make(Catalog::current()->message('bulk_actions.too_many', ['max' => ResourceSchema::MAX_SELECTED]))->status(Status::Danger)->send();
        } else {
            $outcome = new BulkOutcome;
            foreach ($keys as $key) {
                $this->delete($key, $outcome);
            }
            $outcome->toast()->send();
        }
        $list = $this->resources->url($this->resource, 'index');

        return parse_url(url()->previous(), PHP_URL_PATH) === parse_url($list, PHP_URL_PATH) ? redirect()->back(fallback: $list) : redirect($list);
    }

    private function delete(string $key, BulkOutcome $outcome): void
    {
        $record = RecordQuery::ofRoute($this->resource, $key)->first();
        if ($record === null) {
            $outcome->leave(Outcome::Rejected);

            return;
        }
        $title = $this->values->title($this->resource, $record);
        $answer = $this->access->inspect($this->resource, 'delete', $record);
        if ($answer->denied()) {
            $outcome->leave(Outcome::Rejected, $title, $answer->message());

            return;
        }
        try {
            $this->writer->delete($this->resource, $record);
            $outcome->succeed();
        } catch (AuthorizationException $denied) {
            $outcome->leave(Outcome::Rejected, $title, $denied->getMessage());
        } catch (Throwable $failure) {
            if ($failure instanceof ModelNotFoundException && $failure->getModel() === $this->resource->model()) {
                $outcome->leave(Outcome::Rejected);

                return;
            }
            $isWritten = $failure instanceof HttpExceptionInterface && $failure->getStatusCode() < 500;
            if (! $isWritten) {
                report($failure);
            }
            $outcome->leave(Outcome::Failed, $title, $isWritten ? $failure->getMessage() : null);
        }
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
        $query = ListRecords::matching($this->resource->scopedQuery(), $table, ListQuery::read($request, $table));
        $key = $query->getModel()->getRouteKeyName();
        $unticked = array_filter($except ?? [], fn (string $one): bool => Conditions::takesKey($query->getModel(), $key, $one));
        $selected = $query->whereNotIn($query->qualifyColumn($key), $unticked)
            ->orderBy($query->getModel()->getQualifiedKeyName())
            ->limit(ResourceSchema::MAX_SELECTED + 1)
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
