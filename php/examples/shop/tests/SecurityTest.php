<?php

declare(strict_types=1);

use App\Admin\ProductResource;
use App\Enums\Role;
use App\Models\Product;
use Docs\Events\UnfeatureSoldOutProduct;
use Docs\Security\AdminPanelProvider;
use Docs\Security\Snippets;
use Halogen\Events\RecordUpdated;
use Halogen\Panel;
use Illuminate\Log\Events\MessageLogged;
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Log;
use Tests\ServesPanel;
use Tests\TestCase;

use function Pest\Laravel\call;
use function Pest\Laravel\get;
use function Pest\Laravel\withServerVariables;

it('allows the images of the CDN', function () {
    ServesPanel::serve(AdminPanelProvider::class);

    expect(get('/admin/login')->assertOk()->headers->get('Content-Security-Policy'))
        ->toContain("img-src 'self' data: blob: https://cdn.shop.example.com;");
});

it('allows the files of a disk', function () {
    config(['filesystems.disks.s3' => ['driver' => 'local', 'root' => storage_path('app'), 'url' => 'https://files.shop.example.com']]);
    ServesPanel::serve(Snippets::disk());

    expect(get('/admin/login')->assertOk()->headers->get('Content-Security-Policy'))
        ->toContain("img-src 'self' data: blob: https://files.shop.example.com;");
});

it('says where the browser reports', function (Panel $panel, string $header, string $url) {
    ServesPanel::serve($panel);

    expect(get('/admin/login')->assertOk()->headers->get($header))->toMatch("~; report-uri [^;]*{$url};~");
})->with([
    [fn (): Panel => Snippets::logged(), 'Content-Security-Policy', '/admin/csp-reports'],
    [fn (): Panel => Snippets::collected(), 'Content-Security-Policy', 'https://reports.example.com/csp'],
    [fn (): Panel => Snippets::trial(), 'Content-Security-Policy-Report-Only', '/admin/csp-reports'],
]);

it("opens from the shop's network alone", function (string $ip, int $status) {
    ServesPanel::serve(Snippets::network());

    withServerVariables(['REMOTE_ADDR' => $ip])->get('/admin/login')->assertStatus($status);
    ServesPanel::signIn(Role::Admin);
    withServerVariables(['REMOTE_ADDR' => $ip])->get('/admin')->assertStatus($status);
})->with([['203.0.113.10', 200], ['198.51.100.7', 403]]);

it('limits what a user has waiting', function () {
    expect(Snippets::uploads()->definition()->maxPendingUploadBytes)->toBe(209_715_200);
});

it('writes a refusal to the log, without the query of the page', function () {
    ServesPanel::serve(Snippets::logged());
    $logged = [];
    Log::listen(function (MessageLogged $message) use (&$logged): void {
        $logged[] = (string) json_encode($message->context, JSON_UNESCAPED_SLASHES);
    });
    $report = ['csp-report' => ['document-uri' => 'http://localhost/admin/orders?search=ethan', 'effective-directive' => 'img-src', 'blocked-uri' => 'https://elsewhere.example.com/a.png']];

    call('POST', '/admin/csp-reports', server: ['CONTENT_TYPE' => 'application/csp-report'], content: (string) json_encode($report))->assertNoContent();

    expect($logged)->toHaveCount(1)
        ->and($logged[0] ?? '')->toContain('https://elsewhere.example.com')
        ->and(str_contains($logged[0] ?? '', 'ethan'))->toBeFalse();
});

it('takes a product off the home page once its stock is gone', function () {
    /** @var TestCase $this */
    Event::listen(RecordUpdated::class, UnfeatureSoldOutProduct::class);
    ServesPanel::signIn(Role::Admin);
    $product = Product::query()->where('featured', true)->where('stock', '>', 1)->firstOrFail();
    $products = $this->panel()->resource(ProductResource::class);
    $save = function (int $stock) use ($products, $product): void {
        $input = $products->edit($product)->prop('record');
        $products->update($product, [...$input, 'stock' => $stock])->assertSaved();
    };

    $save(1);
    expect($product->refresh()->featured)->toBeTrue();
    $save(0);
    expect($product->refresh()->featured)->toBeFalse();
});
