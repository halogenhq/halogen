<?php

declare(strict_types=1);

namespace Halogen\Barcodes\Tests;

use Halogen\Schema\Status;
use Halogen\Testing\ContractValidator;
use Halogen\Testing\ResourceTester;
use Illuminate\Support\Facades\Gate;
use PHPUnit\Framework\AssertionFailedError;
use PHPUnit\Framework\Attributes\DataProvider;

final class BarcodesTest extends TestCase
{
    private const string SCHEMAS = __DIR__.'/../resources/js/halogen';

    public function test_the_panel_boots_and_serves_the_elements(): void
    {
        $this->assertPluginConforms('barcodes', self::SCHEMAS);
        $this->actingAs(Member::named('Ada'));
        foreach (['barcodes.js', 'barcodes.css', 'barcodes-image.js', 'barcodes-input.js', 'barcodes-scan.js', 'barcodes-labels.js', 'draw.js'] as $file) {
            $this->get("/vendor/barcodes-panel/{$file}")->assertOk();
        }
    }

    #[DataProvider('strays')]
    public function test_a_panel_refuses_a_column_that_no_scan_can_open(string $column, bool $hasResource, string $problem): void
    {
        [StrayPanelProvider::$column, StrayPanelProvider::$hasResource] = [$column, $hasResource];
        app()->register(StrayPanelProvider::class);

        $this->expectException(AssertionFailedError::class);
        $this->expectExceptionMessage($problem);
        $this->assertPanelBoots('stray');
    }

    /** @return array<string, array{string, bool, string}> */
    public static function strays(): array
    {
        return [
            'a number' => ['stock', true, '[stock] of '.Product::class." isn't text"],
            'a model without a resource' => ['barcode', false, 'the [stray] panel has no resource of '.Product::class],
        ];
    }

    public function test_the_elements_get_the_props_that_they_read(): void
    {
        $this->actingAs(Member::named('Ada'));
        $product = $this->product('Pen', '4006381333931');

        $this->products()->create()->assertCustomProps('BarcodesInput', self::SCHEMAS.'/barcodes-input.schema.json');
        $this->products()->index()->assertCustomProps('BarcodesImage', self::SCHEMAS.'/barcodes-image.schema.json');
        $this->products()->show($product)->assertCustomProps('BarcodesImage', self::SCHEMAS.'/barcodes-image.schema.json')
            ->assertProp('record.code', '4006381333931')
            ->assertProp('record.link', "https://shop.example.com/products/{$product->id}");
        $this->products()->show($this->product('Ink'))->assertProp('record.code', null);
    }

    public function test_a_save_checks_the_code(): void
    {
        $this->actingAs(Member::named('Ada'));
        $this->product('Pen', '4006381333931');

        $this->products()->store(['name' => 'Ink', 'barcode' => '4006381333932'])->assertInvalid(['barcode' => 'field is wrong. Compare each digit with the code.']);
        $this->products()->store(['name' => 'Ink', 'barcode' => '4006381333931'])->assertInvalid('barcode');
        $this->products()->store(['name' => 'Ink', 'barcode' => '5901234123457'])->assertNotified(Status::Success);
        $this->products()->store(['name' => 'Nib', 'barcode' => null])->assertNotified(Status::Success);
        $this->assertSame('5901234123457', Product::query()->where('name', 'Ink')->sole()->barcode);
    }

    public function test_a_scan_answers_the_records_that_the_user_may_view(): void
    {
        $pen = $this->product('Pen', '4006381333931', sku: 'pn-1');
        $this->product('Secret', '5901234123457');
        $tin = $this->product('Tin', '0036000291452');

        $this->actingAs(Member::named('Bao'));
        $this->assertSame([['title' => 'Pen', 'label' => 'product', 'url' => "http://localhost/admin/products/{$pen->id}/edit"]], $this->scan(' 4006381333931 '));
        $this->assertSame(['Pen'], array_column($this->scan('pn-1'), 'title'));
        $this->assertSame([], $this->scan('PN-1'));
        $this->assertSame([], $this->scan('5901234123457'));
        $this->assertSame([], $this->scan(''));
        $this->assertSame([], $this->scan(['4006381333931']));
        $this->assertSame([$tin->name], array_column($this->scan('036000291452'), 'title'));

        $this->actingAs(Member::named('Ada'));
        $this->assertSame(['Secret'], array_column($this->scan('5901234123457'), 'title'));
    }

    public function test_an_ability_of_the_application_hides_the_scan_button_and_the_page(): void
    {
        $url = $this->scanUrl();
        Gate::define('useBarcodes', fn (Member $user): bool => $user->name === 'Ada');

        $this->actingAs(Member::named('Bao'));
        $hooks = $this->products()->index()->prop('panel.renderHooks');
        $this->assertSame([], is_array($hooks) ? $hooks : []);
        $this->postJson($url, ['code' => '1'])->assertForbidden();
    }

    public function test_the_action_opens_the_labels_of_the_user_who_chose_the_records(): void
    {
        $this->actingAs(Member::named('Ada'));
        $chosen = [$this->product('Pen', '4006381333931', stock: 3), $this->product('Ink'), $this->product('Nib', '4006381333932')];

        $url = (string) $this->products()->callBulkAction(PrintProductLabels::class, $chosen)->assertRedirect()->headers->get('Location');
        $path = 'barcodes?'.parse_url($url, PHP_URL_QUERY);
        $page = $this->panel()->get($path);
        $this->assertSame([], ContractValidator::describes(self::SCHEMAS.'/barcodes-labels.schema.json', $page->props->props ?? null, 'the props of [BarcodesLabels]'));
        $page->assertProp('props.labels', [['code' => '4006381333931', 'text' => 'Pen', 'quantity' => 3]])->assertProp('props.skipped', 2);

        $this->panel()->get('barcodes?labels=other')->assertNotFound();
        $this->actingAs(Member::named('Bao'));
        $this->panel()->get($path)->assertNotFound();
    }

    public function test_records_without_a_code_that_fits_open_nothing(): void
    {
        $this->actingAs(Member::named('Ada'));

        $this->products()->callBulkAction(PrintProductLabels::class, [$this->product('Ink')])->assertNotified(Status::Danger, 'None of these records has a code that fits.');
    }

    public function test_the_camera_reaches_the_input_and_the_scan_button_of_its_panel_alone(): void
    {
        $this->actingAs(Member::named('Ada'));
        foreach (['admin' => false, 'camera' => true] as $id => $hasCamera) {
            $page = $this->panel($id)->resource(ProductResource::class)->create()->assertCustomProps('BarcodesInput', self::SCHEMAS.'/barcodes-input.schema.json');
            $scan = $this->panel($id)->assertRenderHookProps('BarcodesScan', self::SCHEMAS.'/barcodes-scan.schema.json', 'products');
            $policy = (string) $this->get("/{$id}/products/create")->assertOk()->headers->get('Content-Security-Policy');

            $this->assertSame($hasCamera, str_contains((string) json_encode($page->prop('resource')), 'Use the camera'));
            $this->assertSame($hasCamera, $scan['camera'] !== null);
            $this->assertSame($hasCamera ? 1 : 0, preg_match("/script-src [^;]*'wasm-unsafe-eval'/", $policy));
        }
    }

    public function test_the_words_are_in_vietnamese(): void
    {
        app()->setLocale('vi');
        $this->actingAs(Member::named('Ada'));

        $this->products()->store(['name' => 'Ink', 'barcode' => '40063'])->assertInvalid(['barcode' => '13']);
        $this->assertSame('Quét mã', $this->panel()->assertRenderHookProps('BarcodesScan', self::SCHEMAS.'/barcodes-scan.schema.json', 'products')['labels']['scan'] ?? null);
    }

    private function products(): ResourceTester
    {
        return $this->panel()->resource(ProductResource::class);
    }

    private function product(string $name, ?string $barcode = null, ?string $sku = null, int $stock = 1): Product
    {
        return Product::query()->create(['name' => $name, 'barcode' => $barcode, 'sku' => $sku, 'stock' => $stock]);
    }

    private function scanUrl(): string
    {
        $this->actingAs(Member::named('Ada'));
        $url = $this->panel()->assertRenderHookProps('BarcodesScan', self::SCHEMAS.'/barcodes-scan.schema.json', 'products')['url'] ?? null;
        $this->assertIsString($url);

        return $url;
    }

    /** @return list<array{title: string, label: string, url: string}> */
    private function scan(mixed $code): array
    {
        /** @var list<array{title: string, label: string, url: string}> */
        return $this->postJson('/admin/barcodes/scan', ['code' => $code])->assertOk()->json('records');
    }
}
