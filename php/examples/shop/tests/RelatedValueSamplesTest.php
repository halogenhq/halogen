<?php

declare(strict_types=1);

use App\Admin\CategoryResource;
use App\Admin\Plugins\ReorderPoints;
use App\Admin\TagResource;
use App\Enums\Role;
use App\Models\Product;
use App\Models\Tag;
use Docs\Forms\TagsInput\ProductResource as NamedTags;
use Docs\RelatedValues\Options\ProductResource as ChosenTags;
use Docs\RelatedValues\ProductResource;
use Docs\RelatedValues\ReorderedProductResource;
use Docs\RelatedValues\TagSlugs;
use Halogen\AssetModule;
use Halogen\RelatedValues\Save;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\DB;
use Illuminate\Support\Facades\Storage;
use Tests\Samples\Stepper;
use Tests\ServesPanel;

use function Pest\Laravel\get;
use function Pest\Laravel\getJson;
use function Pest\Laravel\patchJson;
use function Pest\Laravel\post;

/** @param class-string<Halogen\Resource<Product>> $products */
function tagged(string $products = ProductResource::class, Role $role = Role::Admin): Product
{
    Tag::query()->forceCreate(['name' => 'New', 'slug' => 'new']);
    Tag::query()->forceCreate(['name' => 'On sale', 'slug' => 'sale']);
    Stepper::publish('build/halogen-extensions/extensions.js');
    ServesPanel::serve(ServesPanel::panel()->databaseNotifications()->resources([$products, CategoryResource::class, TagResource::class])
        ->assetModules([AssetModule::make('/build/halogen-extensions/extensions.js')->components(['TagPicker', 'CertificatesInput', 'ReorderMark', 'ReorderMarkEntry'])]));
    ServesPanel::signIn($role);
    $product = Product::query()->orderBy('id')->firstOrFail();
    $product->tags()->sync(Tag::query()->where('slug', 'new')->get());

    return $product;
}

/** @return list<string> */
function slugs(Product $product): array
{
    /** @var list<string> */
    return $product->tags()->orderBy('slug')->pluck('slug')->all();
}

it('edits the tags of a product in a component', function () {
    $product = tagged();
    $url = "/admin/products/{$product->slug}";
    expect(get("{$url}/edit")->assertOk()->inertiaProps('record.tag_slugs'))->toBe(['new']);
    getJson('/admin/products/fields/tag_slugs/options?search=SAL')->assertExactJson([['label' => 'On sale', 'value' => 'sale']]);
    getJson('/admin/products/fields/tag_slugs/options?values[]=new')->assertJsonPath('0.value', 'new');

    patchJson($url, ['name' => $product->name, 'tag_slugs' => ['new', 'nowhere']], ['If-Match' => '*'])->assertUnprocessable()->assertJsonFragment(['tag_slugs.1' => ["This tag doesn't exist."]]);
    patchJson($url, ['name' => $product->name, 'tag_slugs' => ['a', 'b', 'c', 'd', 'e', 'f']], ['If-Match' => '*'])->assertJsonFragment(['tag_slugs' => ['Choose up to 5 tags.']]);
    patchJson($url, ['name' => $product->name, 'tag_slugs' => ['sale']], ['If-Match' => '*'])->assertRedirect();
    expect(slugs($product))->toBe(['sale'])
        ->and((new TagSlugs(limit: 5))->version(['sale', 'new']))->toBe(['new', 'sale'])
        ->and((new TagSlugs(limit: 0))->problems())->toBe(['the tag limit is 0, so nobody could add a tag']);
});

it('copies and imports the tags', function () {
    $product = tagged();
    $file = UploadedFile::fake()->createWithContent('rows.csv', "Name,Tags\n{$product->name},\"sale, new\"");
    post('/admin/products/imports', ['file' => $file])->assertSessionHasNoErrors();
    expect(slugs($product))->toBe(['new', 'sale']);

    $copy = $product->replicate()->forceFill(['slug' => 'a-copy', 'sku' => 'COP-1000']);
    $copy->save();
    $save = new Save('tag_slugs', true, fn () => throw new LogicException, fn () => null);
    (new TagSlugs(limit: 5))->replicate($product, $copy, $save);
    expect(slugs($copy))->toBe(['new', 'sale']);
});

it('stores the certificates that the component uploads', function () {
    Storage::fake('local');
    $product = tagged();
    $pdf = UploadedFile::fake()->createWithContent('safety.pdf', "%PDF-1.4\n%%EOF");
    $token = post('/admin/uploads?resource=products&field=certificates', ['file' => $pdf], ['Accept' => 'application/json'])->assertOk()->json('token');
    patchJson("/admin/products/{$product->slug}", ['name' => $product->name, 'certificates' => ['nothing']], ['If-Match' => '*'])->assertJsonFragment(['certificates.0' => ['Upload this file again.']]);
    patchJson("/admin/products/{$product->slug}", ['name' => $product->name, 'certificates' => [$token]], ['If-Match' => '*'])->assertRedirect();
    expect(Storage::disk('local')->allFiles("certificates/{$product->id}"))->toHaveCount(1)->and(Storage::disk('local')->allFiles())->toHaveCount(1);
});

it('shows the reorder points to those who keep the catalog', function (string $resource, Role $role, bool $isShown) {
    /** @var class-string<Halogen\Resource<Product>> $resource */
    $product = tagged($resource, $role);
    DB::table('stock_alert_reorder_points')->insert(['product_id' => $product->id, 'reorder_below' => 12]);
    expect((new ReorderPoints)->load($product->newCollection([$product])))->toHaveCount(1);
    $record = (array) get("/admin/products/{$product->slug}")->assertOk()->inertiaProps('record');
    expect($record['reorder_below'] ?? null)->toBe($isShown ? 12 : null)->and(array_key_exists('reorder_below', $record))->toBe($isShown);
})->with([ProductResource::class, ReorderedProductResource::class])->with([[Role::Admin, true], [Role::Staff, false]]);

it('lets an admin alone add the sale tag', function () {
    $product = tagged(ChosenTags::class);
    getJson('/admin/products/fields/tag_slugs/options')->assertOk()->assertJsonMissingPath('disabledOptions')->assertJsonFragment(['label' => 'On sale', 'value' => 'sale']);
    patchJson("/admin/products/{$product->slug}", ['name' => $product->name, 'slug' => $product->slug, 'tag_slugs' => ['sale']], ['If-Match' => '*'])->assertRedirect();
    expect(slugs($product))->toBe(['sale']);
    ServesPanel::signIn(Role::Staff);
    getJson('/admin/products/fields/tag_slugs/options')->assertOk()->assertJsonPath('disabledOptions', ['sale']);
});

it('creates the tag that the store lacks', function () {
    $product = tagged(NamedTags::class);
    $url = "/admin/products/{$product->slug}";
    expect(get("{$url}/edit")->assertOk()->inertiaProps('record.tag_names'))->toBe(['New']);
    getJson('/admin/products/fields/tag_names/options?search=SAL')->assertExactJson([['label' => 'On sale', 'value' => 'On sale']]);
    patchJson($url, ['name' => $product->name, 'tag_names' => ['New', 'On sale', 'Gift idea']], ['If-Match' => '*'])->assertRedirect();
    expect(slugs($product))->toBe(['gift-idea', 'new', 'sale']);
});
