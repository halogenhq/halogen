<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Files\HoldsFiles;
use Halogen\Form\ChoosesRecords;
use Halogen\Form\FormTree;
use Halogen\Form\MorphKey;
use Halogen\Form\OfferedRecords;
use Halogen\Http\PageResource;
use Halogen\Http\ResourceActions;
use Halogen\RecordPage;
use Halogen\Relations\RelationManagers;
use Halogen\Table\Column;
use Halogen\Table\EditableColumn;
use Halogen\Table\FormFilter;
use Halogen\Table\Lens;
use Halogen\Table\SelectColumn;
use Halogen\Table\SelectFilter;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Arr;
use Illuminate\Testing\TestResponse;
use PHPUnit\Framework\Assert;
use Symfony\Component\HttpFoundation\Response;

/** That a resource keeps to the tenant whom the panel's tester names. */
trait AssertsTenantIsolation
{
    /**
     * Asserts that the user reaches nothing of another tenant's record, and that none of the requests writes to it: the
     * lists, their searches, the global search, the record's pages, a save, a cell, the order of a list, each action, the
     * options of the panel's selects, an upload to it and an export of its key.
     *
     *     $this->panel('admin', $home)->resource(CouponResource::class)->assertTenantIsolation($theirs);
     */
    public function assertTenantIsolation(Model $other): self
    {
        $before = $this->rowOf($other);
        Assert::assertNotNull($before, 'The record of another tenant has no row: create it first.');
        $count = $this->rows($other);
        $title = $this->titleOf($other);

        foreach (['', ...array_map(fn (Lens $lens): string => $lens->name, $this->resource->lens() === null ? $this->resource->resolveLenses() : [])] as $lens) {
            $list = $lens === '' ? $this : $this->lens($lens);
            $list->index()->assertCanNotSeeTableRecords($other);
            $list->search($title)->index()->assertCanNotSeeTableRecords($other);
        }
        $this->findsNothingOf($other, $title);
        $this->readsNothingOf($other);
        $this->writesNothingTo($other);
        $this->offersNothingOf($other, $title);
        $this->exportsNothingOf($other);

        Assert::assertSame($before, $this->rowOf($other), $this->told('changed a record of another tenant'));
        Assert::assertSame($count, $this->rows($other), $this->told('added a record, or deleted one of another tenant'));

        return $this;
    }

    /**
     * Asserts that a record belongs to the tenant whatever the form says, and that the form refuses each record of another
     * tenant that it chooses.
     *
     * @param  array<string, mixed>  $values  Those of a new record, with the column of its tenant naming another.
     * @param  list<array<string, mixed>>  $refused  Forms that each choose a record of another tenant.
     */
    public function assertTenantOwns(array $values, array $refused = []): self
    {
        $model = new ($this->resource->model());
        $known = $model->newQueryWithoutScopes()->pluck($model->getQualifiedKeyName())->all();
        $this->store($values)->assertValid()->assertRedirect();
        $made = $model->newQueryWithoutScopes()->whereNotIn($model->getQualifiedKeyName(), $known)->pluck($model->getQualifiedKeyName())->all();
        Assert::assertCount(1, $made, $this->told('should have created one record'));
        $record = $model->newQueryWithoutScopes()->whereKey($made[0])->firstOrFail();
        $this->read(WireNames::segment($record))->assertOk();

        foreach ($refused as $at => $form) {
            $count = $this->rows($model);
            $answer = $this->panel->post($this->path(), $form);
            Assert::assertSame(422, $answer->getStatusCode(), $this->told("should refuse the form [{$at}], which chooses a record of another tenant").FailureCause::of($answer));
            Assert::assertSame($count, $this->rows($model), $this->told("saved the form [{$at}], which chooses a record of another tenant"));
        }

        return $this;
    }

    /** By the pages of the record that the results and their buttons lead to. */
    private function findsNothingOf(Model $other, string $title): void
    {
        $answer = $this->panel->fetch('global-search?'.Arr::query(['search' => $title]));
        // A panel may have none.
        if ($answer->getStatusCode() !== 200) {
            return;
        }
        $key = WireNames::key($other);
        $page = '/'.$this->path(rawurlencode($key)).'/';
        $groups = (array) $answer->json();
        array_walk_recursive($groups, function (mixed $value, int|string $name) use ($key, $page): void {
            if ($name !== 'url' || ! is_string($value)) {
                return;
            }
            $path = (string) parse_url($value, PHP_URL_PATH);
            parse_str((string) parse_url($value, PHP_URL_QUERY), $query);
            // A simple resource opens the record on its list.
            $isOnList = str_ends_with($path, '/'.$this->path()) && ($query['edit'] ?? null) === $key;
            Assert::assertFalse($isOnList || str_contains("{$path}/", $page), $this->told("finds the record [{$key}] of another tenant in the global search"));
        });
    }

    private function readsNothingOf(Model $other): void
    {
        $key = WireNames::segment($other);
        $this->isMissing("{$key}/record-view", $this->read("{$key}/record-view"));
        $this->isMissing($key, $this->read($key));
        if (! $this->resource->isSimple()) {
            $this->isMissing("{$key}/edit", $this->read("{$key}/edit"));
        }
        foreach ($this->resource->recordSubNavigation() as $item) {
            if ($item->own !== null) {
                $page = app()->make($item->own);
                assert($page instanceof RecordPage);
                $slug = $page->slug();
                $this->isMissing("{$key}/{$slug}", $this->read("{$key}/{$slug}"));
            }
        }
    }

    private function writesNothingTo(Model $other): void
    {
        $key = WireNames::key($other);
        $segment = WireNames::segment($other);
        $forged = array_map(fn (mixed $value): mixed => is_string($value) ? "{$value} (forged)" : $value, $other->attributesToArray());
        $this->isMissing('a save', $this->panel->post($this->path($segment), [...$forged, '_method' => 'PATCH']));
        $this->isMissing('the validation of a save', $this->validate($forged, $key));
        foreach (array_slice($this->resource->resolveForm()->fields, 0, 1) as $field) {
            $this->isMissing('a live field', $this->formState($field->name(), $forged, $key));
        }

        $table = $this->resource->resolveTable();
        $columns = [...array_filter($table->columns, fn (Column $column): bool => $column instanceof EditableColumn), ...array_filter([$table->board?->column, $table->calendar?->span->start, $table->planner?->span->start])];
        foreach (array_unique(array_map(fn ($column): string => $column->name(), $columns)) as $column) {
            $this->isMissing("the cell [{$column}]", $this->panel->write('PATCH', $this->path("{$segment}/columns/{$column}"), ['value' => $forged[$column] ?? null], $this->path()));
        }
        if ($table->expansion !== null) {
            $this->isMissing('what a row opens', $this->read("{$segment}/expansion"));
        }
        if ($table->position !== null) {
            $sent = $table->nesting() === null ? ['keys' => [$key]] : ['key' => $key, 'parent' => null, 'before' => null];
            $this->isMissing('a list in another order', $this->panel->write('POST', $this->path('reorderings'), $sent, $this->path()));
        }

        $actions = app(ResourceActions::class);
        foreach (array_unique(['delete', ...array_map(fn ($action): string => $action->name, $actions->ofRows($this->resource)->all())]) as $action) {
            $this->isMissing("the action [{$action}]", $this->panel->post($this->path("{$segment}/actions/{$action}"), []));
            $this->isMissing("the modal of [{$action}]", $this->read("{$segment}/action-modal?".http_build_query(['action' => $action])));
        }
        foreach ($actions->ofToolbar($this->resource)->all() as $action) {
            if ($action->isOnRecords()) {
                $this->callBulkAction($action->name, [$key]);
            }
        }
        foreach (app(RelationManagers::class)->of($this->resource) as $manager) {
            $at = "{$segment}/relations/{$manager->name}";
            $this->isMissing("the relation [{$manager->name}]", $this->panel->post($this->path($at), []));
            $this->isMissing("the options of the relation [{$manager->name}]", $this->read("{$at}/fields/any/options"));
        }
        $files = array_find($this->resource->resolveForm()->fields, fn ($field): bool => $field instanceof HoldsFiles && $field->takesFiles());
        if ($files !== null) {
            $query = http_build_query(['resource' => $this->resource->path(), 'record' => $key, 'field' => $files->name()]);
            $this->isMissing('an upload', $this->panel->post("uploads?{$query}", ['file' => UploadedFile::fake()->image('forged.png')]));
        }
    }

    /** Of the selects and the filters of the panel's resources that choose a record of its model. */
    private function offersNothingOf(Model $other, string $title): void
    {
        $key = WireNames::option($other);
        foreach ($this->panel->resources() as $resource) {
            if ($resource instanceof PageResource || $resource->parentResource() !== null || $resource->lens() !== null) {
                continue;
            }
            $places = [];
            foreach (FormTree::declared($resource->resolveForm()->fields) as $place => $field) {
                foreach ($field instanceof MorphKey ? $field->types : ['' => $field instanceof ChoosesRecords ? $field->relatedRecords() : null] as $type => $offered) {
                    if ($offered instanceof OfferedRecords && $offered->model === $other::class) {
                        $places["fields/{$place}"] = $type === '' ? [] : ['parent' => $type];
                    }
                }
            }
            foreach ($resource->resolveTable()->filters as $filter) {
                if ($filter instanceof SelectFilter && $filter->offeredRecords()?->model === $other::class) {
                    $places["filters/{$filter->name}"] = [];
                }
                foreach ($filter instanceof FormFilter ? $filter->form()->fields : [] as $field) {
                    if ($field instanceof ChoosesRecords && $field->relatedRecords()?->model === $other::class) {
                        $places["filters/{$filter->name}/fields/{$field->name()}"] = [];
                    }
                }
            }
            foreach ($resource->resolveTable()->columns as $column) {
                if ($column instanceof SelectColumn && $column->relation() !== null && isset($places["fields/{$column->name()}"])) {
                    $places["columns/{$column->name()}"] = [];
                }
            }
            foreach ($places as $place => $asked) {
                foreach ([['search' => ''], ['search' => $title], ['values' => [$key]]] as $query) {
                    $answer = $this->panel->fetch("{$resource->path()}/{$place}/options?".http_build_query([...$asked, ...$query]));
                    $body = json_decode((string) $answer->getContent(), true);
                    $options = is_array($body) ? [...Arr::pluck($body, 'value'), ...Arr::pluck((array) ($body['data'] ?? []), 'value')] : [];
                    Assert::assertNotContains($key, array_map(strval(...), array_filter($options, is_scalar(...))), $this->told("offers a record of another tenant in [{$place}] of [{$resource->path()}]"));
                }
            }
        }
    }

    private function exportsNothingOf(Model $other): void
    {
        if ($this->resource->resolveExporter() === null) {
            return;
        }
        $started = $this->panel->write('POST', $this->path('exports'), ['format' => 'csv', 'keys' => [WireNames::key($other)]], $this->path());
        $file = $started->headers->get('X-Inertia-Location');
        if ($file === null) {
            return;
        }
        $lines = array_filter(explode("\n", trim($this->panel->download($file)->streamedContent())));
        Assert::assertLessThanOrEqual(1, count($lines), $this->told('exports a record of another tenant'));
    }

    /** @return TestResponse<Response> */
    private function read(string $path): TestResponse
    {
        return $this->panel->fetch($this->path($path));
    }

    /** @param TestResponse<Response> $answer */
    private function isMissing(string $what, TestResponse $answer): void
    {
        Assert::assertContains($answer->getStatusCode(), [403, 404], $this->told("answers {$what} of another tenant's record with {$answer->getStatusCode()}, and not as one that it doesn't have").FailureCause::of($answer));
    }

    private function titleOf(Model $other): string
    {
        $name = $this->resource->resolveRecordTitle()?->name();
        $title = $name === null ? null : $other->getAttribute($name);

        return is_string($title) && $title !== '' ? $title : WireNames::key($other);
    }

    /** @return array<mixed>|null */
    private function rowOf(Model $record): ?array
    {
        $row = $record->newQueryWithoutScopes()->whereKey($record->getKey())->toBase()->first();

        return $row === null ? null : (array) $row;
    }

    private function rows(Model $record): int
    {
        return $record->newQueryWithoutScopes()->toBase()->count();
    }

    private function told(string $said): string
    {
        return "Under this tenant, the resource [{$this->resource->path()}] {$said}.";
    }
}
