<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Closure;
use Halogen\Action\DeleteAction;
use Halogen\Action\Page;
use Halogen\Http\ResourceAccess;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Arr;
use Illuminate\Support\Facades\Session;
use Illuminate\Support\ViewErrorBag;
use Illuminate\Testing\TestResponse;
use PHPUnit\Framework\Assert;
use Symfony\Component\HttpFoundation\Response;

/**
 * Every page and write of a resource, as a user who may do all of it and as users who may not.
 *
 * @internal
 */
final readonly class SmokeTest
{
    // Longer than any panel's least.
    private const string PASSWORD = 'smoke-Test-password-2026';

    private const string DATES = '1970-01-01..2999-12-31';

    /** @param \Halogen\Resource<Model> $resource */
    public function __construct(private ResourceTester $tester, private PanelTester $panel, private Resource $resource) {}

    /**
     * @param  Closure(): Model  $factory
     * @param  list<Authenticatable>  $refusing
     */
    public function run(Authenticatable $user, Closure $factory, array $refusing): void
    {
        $record = $factory();
        $this->panel->signIn($user);
        $denied = $this->denied($record);
        Assert::assertSame([], $denied, $this->at('the start: its first user may do everything, and the policy denies them '.implode(', ', $denied)));
        $this->lists();
        if ($this->resource->hasCreatePage()) {
            $this->opens($this->tester->create(...), 'the create page');
        }
        $edit = $this->resource->hasEditPage() ? $this->opens(fn (): HalogenPage => $this->tester->edit($record), 'the edit page') : null;
        if ($this->access()->opens($this->resource, Page::View, $record) && ! $this->resource->isSimple()) {
            $this->opens(fn (): HalogenPage => $this->tester->show($record), 'the View page');
        }
        if ($edit !== null) {
            $this->saves($this->tester->update($record, $edit->input()), "an update with the edit page's values");
        }
        $this->saves($this->tester->callAction(DeleteAction::class, $record), 'a delete');
        $key = WireNames::key($record);
        Assert::assertNotContains($key, $this->opens($this->tester->index(...), 'the list after a delete')->recordKeys(), $this->at('the list after a delete, which still shows the record'));
        if ($edit !== null && $this->resource->hasCreatePage()) {
            $this->saves($this->tester->store(self::created($edit)), "a create with the deleted record's values");
        }
        foreach ($refusing as $other) {
            $this->refuses($user, $other, $factory());
        }
    }

    private function lists(): void
    {
        $table = $this->opens($this->tester->index(...), 'the list')->prop('resource.table');
        foreach (self::named(data_get($table, 'columns')) as $name => $column) {
            foreach (($column['sortable'] ?? false) === true ? [$name, "-{$name}"] : [] as $sort) {
                $this->opens($this->tester->query('sort', $sort)->index(...), "the list sorted by [{$sort}]");
            }
        }
        foreach (self::named(data_get($table, 'filters')) as $name => $filter) {
            foreach ($this->values($name, $filter) as $value) {
                $this->opens($this->tester->query('filter', [$name => $value])->index(...), "the list filtered by [{$name}]");
            }
        }
        foreach (array_keys(self::named(data_get($table, 'tabs'))) as $tab) {
            $this->opens($this->tester->tab($tab)->index(...), "the list's tab [{$tab}]");
        }
    }

    /**
     * @param  array<mixed>  $filter
     * @return list<string|list<string>>
     */
    private function values(string $name, array $filter): array
    {
        if ($filter['component'] === 'TernaryFilter') {
            return ['1', '0'];
        }
        if ($filter['component'] !== 'SelectFilter') {
            return [$filter['component'] === 'DateFilter' ? self::DATES : '1'];
        }
        $options = $filter['options'] ?? null;
        $first = is_array($options) ? array_key_first($options) : $this->offered($name);

        return match (true) {
            $first === null => [],
            ($filter['multiple'] ?? false) === true => [[(string) $first]],
            default => [(string) $first],
        };
    }

    /** The first of a relationship filter's choices. */
    private function offered(string $filter): ?string
    {
        $answer = $this->panel->fetch("{$this->resource->path()}/filters/{$filter}/options");
        Assert::assertSame(Response::HTTP_OK, $answer->getStatusCode(), $this->at("the options of the filter [{$filter}]").FailureCause::of($answer));
        $first = $answer->json('0.value');

        return is_scalar($first) ? (string) $first : null;
    }

    private function refuses(Authenticatable $user, Authenticatable $other, Model $record): void
    {
        $edit = $this->resource->hasEditPage() ? $this->tester->edit($record) : null;
        $this->panel->signIn($other);
        $isOut = $this->panel->fetch($this->resource->path())->getStatusCode() === Response::HTTP_FORBIDDEN;
        $denied = $isOut ? ['viewAny', 'create', 'update', 'delete'] : $this->denied($record);
        Assert::assertNotSame([], $denied, $this->at('a user whom it should refuse something, and who may do everything'));
        if (in_array('viewAny', $denied, true)) {
            $this->shuts($this->resource->path(), 'the list, to a user who may not open it');
        }
        if ($edit !== null && in_array('create', $denied, true) && $this->resource->hasCreatePage()) {
            $this->unwritten($this->tester->store(self::created($edit)), 'a create by a user who may not');
        }
        if ($edit !== null && in_array('update', $denied, true)) {
            $this->unwritten($this->tester->update($record, $edit->input()), 'an update by a user who may not');
            if (! $this->resource->isSimple()) {
                $this->shuts("{$this->resource->path()}/".WireNames::segment($record).'/edit', 'the edit page, to a user who may not open it');
            }
        }
        if (in_array('delete', $denied, true)) {
            $this->unwritten($this->tester->callAction(DeleteAction::class, $record), 'a delete by a user who may not');
        }
        $this->panel->signIn($user);
        if ($edit !== null) {
            $this->opens(fn (): HalogenPage => $this->tester->edit($record), 'the record that a user should not have deleted');
        }
    }

    /** @return list<string> */
    private function denied(Model $record): array
    {
        $asked = ['viewAny', ...($this->resource->hasCreatePage() ? ['create'] : []), 'update', 'delete'];

        return array_values(array_filter($asked, fn (string $ability): bool => ! $this->access()->allows($this->resource, $ability, in_array($ability, ['update', 'delete'], true) ? $record : null)));
    }

    private function access(): ResourceAccess
    {
        return app(ResourceAccess::class);
    }

    /** @param Closure(): HalogenPage $open */
    private function opens(Closure $open, string $step): HalogenPage
    {
        $page = $open();
        Assert::assertSame(Response::HTTP_OK, $page->status, $this->at($step).$page->cause());

        return $page;
    }

    private function shuts(string $path, string $step): void
    {
        $answer = $this->panel->fetch($path);
        $status = $answer->getStatusCode();
        Assert::assertContains($status, [Response::HTTP_FORBIDDEN, Response::HTTP_NOT_FOUND], $this->at("{$step}, which answered {$status}").FailureCause::of($answer));
    }

    /** @param TestResponse<Response> $answer */
    private function saves(TestResponse $answer, string $step): void
    {
        $bag = Session::get('errors');
        $errors = $bag instanceof ViewErrorBag ? $bag->getBag('default')->all() : [];
        Assert::assertTrue($errors === [] && $answer->isRedirect(), $this->at("{$step}, which answered {$answer->getStatusCode()}: ".implode(' ', array_filter($errors, is_string(...)))).FailureCause::of($answer));
    }

    private function unwritten(PanelResponse $answer, string $step): void
    {
        $status = $answer->getStatusCode();
        if (in_array($status, [Response::HTTP_FORBIDDEN, Response::HTTP_NOT_FOUND], true)) {
            return;
        }
        // An Inertia visit goes back to its page, which tells why.
        $toasts = array_column(Arr::wrap(data_get(Session::get('inertia.flash_data'), 'toasts')), 'status');
        Assert::assertTrue($answer->isRedirect() && in_array('danger', $toasts, true), $this->at("{$step}, which answered {$status}").FailureCause::of($answer));
    }

    private function at(string $step): string
    {
        return "The smoke test of [{$this->resource->path()}] failed at {$step}.";
    }

    /** @return array<string, mixed> */
    private static function created(HalogenPage $edit): array
    {
        return self::filled($edit->components(), $edit->input(Operation::Create));
    }

    /**
     * The values with a password in each field of one, and without the files, which a second record can't share.
     *
     * @param  array<mixed>  $components
     * @param  array<mixed>  $input
     * @return array<string, mixed>
     */
    private static function filled(array $components, array $input): array
    {
        foreach (array_filter($components, is_array(...)) as $component) {
            $name = self::text($component['name'] ?? null);
            $children = is_array($component['children'] ?? null) ? $component['children'] : [];
            $relation = $name === '' ? self::text(data_get($component, 'relationship.name')) : '';
            $at = $relation === '' ? $name : $relation;
            $held = is_array($input[$at] ?? null) ? $input[$at] : [];
            if ($relation !== '') {
                if ($held !== []) {
                    $input[$relation] = self::filled($children, $held);
                }
            } elseif ($component['component'] === 'TextInput' && ($component['type'] ?? null) === 'password') {
                $input[$name] = self::PASSWORD;
            } elseif ($component['component'] === 'FileUpload') {
                unset($input[$name]);
            } elseif ($component['component'] === 'Repeater' && $held !== []) {
                $input[$name] = array_map(fn (mixed $item): mixed => is_array($item) ? self::filled($children, $item) : $item, $held);
            } elseif ($component['component'] === 'Builder' && $held !== []) {
                $blocks = array_column((array) $component['blocks'], 'children', 'name');
                $input[$name] = array_map(function (mixed $item) use ($blocks): mixed {
                    $fields = is_array($item) ? $blocks[self::text($item['type'] ?? null)] ?? null : null;

                    return is_array($item) && is_array($fields) && is_array($item['data'] ?? null) ? [...$item, 'data' => self::filled($fields, $item['data'])] : $item;
                }, $held);
            } elseif ($name === '') {
                $input = self::filled($children, $input);
            }
        }

        /** @var array<string, mixed> */
        return $input;
    }

    /**
     * Those with a name by it, in their groups too.
     *
     * @return array<string, array<mixed>>
     */
    private static function named(mixed $items): array
    {
        $named = [];
        foreach (is_array($items) ? $items : [] as $item) {
            if (is_array($item) && is_string($item['name'] ?? null)) {
                $named[$item['name']] = $item;
            }
            $named += self::named(is_array($item) ? $item['columns'] ?? null : null);
        }

        return $named;
    }

    private static function text(mixed $value): string
    {
        return is_string($value) ? $value : '';
    }
}
