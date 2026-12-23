<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use App\Models\User;
use Halogen\Declarations;
use Halogen\Form\Form;
use Halogen\Http\ActionSchema;
use Halogen\Http\FormChoices;
use Halogen\Http\ListTables;
use Halogen\Http\ResourceSchema;
use Halogen\Resource;
use Halogen\Table\Table;
use Tests\SampleResource;

use function Pest\Laravel\actingAs;

/** @return array<string, array{string, string}> Each sample's file and ID, by its ID. */
function samples(): array
{
    $samples = [];
    foreach ([...glob(dirname(__DIR__).'/docs/forms/*.php') ?: [], ...glob(dirname(__DIR__).'/docs/tables/*.php') ?: []] as $file) {
        preg_match_all('/^ *\/\/ #region (\S+)$/m', (string) file_get_contents($file), $regions);
        foreach ($regions[1] as $id) {
            $samples["{$id} in ".basename($file)] = [$file, $id];
        }
    }

    return $samples;
}

function sample(string $file, string $id): Form|Table
{
    /** @var array<string, Form|Table> $samples */
    $samples = require $file;

    return $samples[$id];
}

/**
 * Shop's resources of the other models, which a field that chooses their records names.
 *
 * @return list<\Halogen\Resource<*>>
 */
function others(SampleResource $resource): array
{
    $resources = [new OrderResource, new CustomerResource, new ProductResource, new CategoryResource, new OrderItemResource, new TagResource];

    return array_values(array_filter($resources, fn (Resource $other): bool => $other->model() !== $resource->model()));
}

it('declares what the panel can serve', function (string $file, string $id) {
    $resource = new SampleResource(sample($file, $id));
    // No table holds the models of docs/app.
    if (str_starts_with($resource->model(), 'Docs')) {
        expect($resource->resolveForm()->fields)->not->toBe([]);

        return;
    }

    app(Declarations::class)->checkWithSchema([$resource, ...others($resource)]);
    expect($resource->model())->toBeString();
})->with(samples(...));

it('builds what its preview shows', function (string $file, string $id) {
    // A request makes the panel current, as the fields of related records need.
    actingAs(User::query()->where('email', 'admin@example.com')->firstOrFail())->get('/admin/orders');
    /** @var array{form?: mixed, resource?: array{form?: mixed, table: array<string, mixed>}} $expected */
    $expected = decoded(json_decode((string) file_get_contents(scene($id))));
    $sample = sample($file, $id);
    $resource = new SampleResource($sample);
    if ($sample instanceof Form) {
        expect(decoded($sample->toSchema(app(ActionSchema::class)->form($resource, $sample->fields, null), app(FormChoices::class)->grant())))->toEqual($expected['form'] ?? $expected['resource']['form'] ?? null);

        return;
    }

    /** @var array{table: array<string, mixed>} $schema */
    $schema = decoded(app(ResourceSchema::class)->of($resource, app(ActionSchema::class)->form($resource, [], null), app(ListTables::class)->of($resource)));
    // Each list edits and deletes its records until a builder places the actions (T78.13).
    $placed = ['recordActions' => [], 'toolbarActions' => [], 'headerActions' => []];
    expect([...$schema['table'], ...$placed])->toEqual([...$expected['resource']['table'] ?? [], ...$placed]);
})->with(fn (): array => array_filter(samples(), fn (array $sample): bool => is_file(scene($sample[1]))));
