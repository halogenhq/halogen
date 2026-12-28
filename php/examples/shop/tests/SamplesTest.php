<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use App\Models\Customer;
use App\Models\Supplier;
use App\Models\User;
use Docs\Policies\CustomerPolicy;
use Halogen\Declarations;
use Halogen\Entries\Infolist;
use Halogen\Form\Form;
use Halogen\Http\ActionSchema;
use Halogen\Http\FormChoices;
use Halogen\Http\ListTables;
use Halogen\Http\RecordEntries;
use Halogen\Http\ResourceSchema;
use Halogen\Resource;
use Halogen\Table\Table;
use Illuminate\Support\Facades\Artisan;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\Facades\Http;
use Illuminate\Support\Facades\Storage;
use Tests\SampleResource;

use function Pest\Laravel\actingAs;

/** @return array<string, array{string, string}> Each sample's file and ID, by its ID. */
function samples(): array
{
    $samples = [];
    foreach (glob(dirname(__DIR__).'/docs/{customization,forms,infolists,resources,tables}/*.php', GLOB_BRACE) ?: [] as $file) {
        preg_match_all('/\'([\w-]+(?:\/[\w-]+)+)\' =>/', (string) file_get_contents($file), $returned);
        foreach ($returned[1] as $id) {
            $samples["{$id} in ".basename($file)] = [$file, $id];
        }
    }

    return $samples;
}

function sample(string $file, string $id): Form|Table|Infolist
{
    /** @var array<string, Form|Table|Infolist> $samples */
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

beforeEach(function () {
    // The app of a sample that stores its files on S3 requires the driver's package, which Shop does without.
    Storage::fake('s3');
    Http::fake(['api.analytics.example/*' => Http::response([]), 'api.carrier.example/*' => Http::response(['10263' => 'Out for delivery'])]);
    Gate::policy(User::class, CustomerPolicy::class);
    Gate::policy(Customer::class, CustomerPolicy::class);
});

it('declares what the panel can serve', function (string $file, string $id) {
    $resource = new SampleResource(sample($file, $id));
    // No table holds the models of docs/app, nor the supplier's columns.
    if (str_starts_with($resource->model(), 'Docs') || $resource->model() === Supplier::class) {
        expect($resource->resolveForm()->fields)->not->toBe([]);

        return;
    }

    if ($id === 'tables/search/stored-vector') {
        Artisan::call('migrate', ['--path' => dirname(__DIR__).'/docs/database/samples/2026_12_24_000005_store_products_search_vector.php', '--realpath' => true]);
    }
    app(Declarations::class)->checkWithSchema([$resource, ...others($resource)]);
    expect($resource->model())->toBeString();
})->with(samples(...));

it('builds what its preview shows', function (string $file, string $id) {
    // A request makes the panel current, as the fields of related records need.
    actingAs(User::query()->where('email', 'admin@example.com')->firstOrFail())->get('/admin/orders');
    /** @var array{form?: mixed, resource?: array{form?: mixed, infolist?: mixed, table: array<string, mixed>}, infolist?: mixed, record?: array<string, mixed>} $expected */
    $expected = decoded(json_decode((string) file_get_contents(scene($id))));
    $sample = sample($file, $id);
    $resource = new SampleResource($sample);
    if ($sample instanceof Form) {
        // The scene holds the region alone, without the country's field that its options come from.
        $fields = $id === 'forms/select/empty-message' ? array_slice($sample->fields, 1) : $sample->fields;
        $form = $expected['form'] ?? $expected['resource']['form'] ?? null;
        expect(drawnAs($form, decoded($sample->toSchema(app(ActionSchema::class)->form($resource, $fields, null), app(FormChoices::class)->grant()))))->toEqual($form);

        return;
    }

    if ($sample instanceof Infolist) {
        // A condition and a button of the record read it.
        $record = (new ($resource->model()))->forceFill(array_filter($expected['record'] ?? [], is_scalar(...)));
        /** @var array<string, mixed> $infolist */
        $infolist = decoded(app(RecordEntries::class)->infolist($resource, $sample, $record)->infolist);
        // The scene's panel names no language of its content.
        expect(array_diff_key($infolist, ['locales' => true]))->toEqual($expected['infolist'] ?? $expected['resource']['infolist'] ?? null);

        return;
    }

    /** @var array{table: array<string, mixed>} $schema */
    $schema = decoded(app(ResourceSchema::class)->of($resource, app(ActionSchema::class)->form($resource, [], null), app(ListTables::class)->of($resource)));
    // Each list edits and deletes its records until a builder places the actions (T78.13).
    $placed = ['recordActions' => [], 'toolbarActions' => [], 'headerActions' => []];
    $table = $expected['resource']['table'] ?? [];
    // A scene shows fewer records on a page than any sample, so that its table has a second page.
    $paged = ($table['defaultPaginationPageOption'] ?? 10) < 10 ? array_intersect_key($table, ['paginationPageOptions' => true, 'defaultPaginationPageOption' => true]) : [];
    expect(drawnAs($table, [...array_diff_key($schema['table'], ['locales' => true]), ...$placed, ...$paged]))->toEqual([...$table, ...$placed]);
})->with(fn (): array => array_filter(samples(), fn (array $sample): bool => is_file(scene($sample[1]))));
