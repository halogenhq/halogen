<?php

declare(strict_types=1);

use Halogen\Http\Catalog;
use Halogen\Http\FirstPaint;
use Halogen\Tests\PluginTestCase;
use Illuminate\Support\Facades\Auth;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;

uses(PluginTestCase::class);

it('paints the sidebar of the panel before the bundle runs', function () {
    actingAs(user('admin'));
    $html = (string) get('/workshop')->assertOk()->getContent();
    $shell = substr($html, (int) strpos($html, '<div data-halogen-shell'));

    expect($shell)->toContain('data-halogen-shell="app" data-breakpoint="lg"', 'aria-hidden="true"', '<div class="header"></div>')
        ->and(substr_count($shell, '<div class="item'))->toBeGreaterThan(1)
        ->and($shell)->not->toContain('<form', 'data-collapsed')
        ->and($html)->toContain('@media(min-width: 64rem)', '#app:not(:empty) ~ [data-halogen-shell]');
});

it('paints the title and the width of a page where a prop holds them', function (string $component, array $props, string $title, string $width) {
    /** @var array<string, mixed> $props */
    $paint = new FirstPaint($component, ['panel' => ['maxContentWidth' => '6xl'], ...$props], Catalog::current());

    expect($paint->title)->toBe($title)->and($paint->width)->toBe($width);
})->with(function (): Generator {
    $resource = ['navigationLabel' => 'Posts', 'modelLabel' => 'post', 'maxContentWidth' => 'full'];

    yield 'a dashboard' => ['Halogen/Dashboard', ['dashboard' => ['title' => 'Newsroom']], 'Newsroom', '6xl'];
    yield 'a list' => ['Halogen/Resources/Index', ['resource' => $resource], 'Posts', 'full'];
    yield 'a list with a heading' => ['Halogen/Resources/Index', ['resource' => $resource, 'heading' => ['title' => 'Posts of the week', 'heading' => 'This week']], 'This week', 'full'];
    yield 'a new record' => ['Halogen/Resources/Create', ['resource' => $resource], '', 'full'];
    yield 'a page of the host' => ['Reports/Show', ['title' => 'Reports', 'view' => 2], '', '6xl'];
});

it('paints the title of a record\'s page by its record', function (array $props, string $title) {
    /** @var array<string, mixed> $props */
    $resource = ['recordTitleAttribute' => 'title', 'recordRouteKeyName' => 'id'];
    $paint = new FirstPaint('Halogen/Resources/Edit', ['resource' => $resource, ...$props], Catalog::current());

    expect($paint->title)->toBe($title);
})->with([
    'the title\'s column' => [['record' => ['id' => 7, 'title' => 'Phở']], 'Phở'],
    'the title it gives' => [['record' => ['id' => 7, 'title' => 'Phở', '$title' => 'Phở, the post']], 'Phở, the post'],
    'its key' => [['record' => ['id' => 7]], '7'],
    'no title' => [['record' => ['id' => 7, 'title' => null]], ''],
    'the page\'s own header' => [['record' => ['id' => 7], 'heading' => ['title' => 'The cover']], 'The cover'],
]);

it('gives a page the width of a form that stands alone', function (string $component, array $props, array $painted) {
    /** @var array<string, mixed> $props */
    $paint = new FirstPaint($component, ['panel' => ['maxContentWidth' => '6xl'], 'record' => ['$title' => 'Phở'], ...$props], Catalog::current());

    expect([$paint->title, $paint->width, $paint->formWidth, $paint->hangsOnForm])->toBe($painted);
})->with([
    'a form whose cards say how wide it is' => ['Halogen/Resources/View', ['resource' => ['form' => []]], ['Phở', '6xl', '', true]],
    'a narrow form' => ['Halogen/Resources/View', ['resource' => ['form' => ['maxWidth' => 'xl']]], ['Phở', '6xl', 'xl', false]],
    'a form wider than the page' => ['Halogen/Resources/View', ['resource' => ['form' => ['maxWidth' => '7xl']]], ['Phở', '6xl', '', false]],
    'a table beside the form' => ['Halogen/Resources/Edit', ['resource' => ['form' => ['maxWidth' => 'xl']], 'relationManagers' => ['comments'], 'headerWidgets' => []], ['Phở', '6xl', '', false]],
    'an infolist' => ['Halogen/Resources/View', ['resource' => ['form' => ['maxWidth' => 'xl'], 'infolist' => ['components' => []]]], ['', '6xl', '', false]],
    'a page with a table' => ['Halogen/Pages/Show', ['page' => ['title' => 'Reports', 'maxContentWidth' => 'full', 'form' => []], 'table' => ['columns' => []]], ['Reports', 'full', '', false]],
]);

it('paints the title of a list before the bundle runs', function () {
    actingAs(user('admin'));

    expect((string) get('/workshop/users')->assertOk()->getContent())->toContain('<div class="title"><bdi>Users</bdi></div>');
});

it('draws the login as a plain form, which keeps the address of a refused one', function () {
    $html = (string) get('/workshop/login')->assertOk()->getContent();
    expect($html)->toContain('<form class="card" method="post" action="http://localhost/workshop/login" data-halogen-login>', 'name="_token"', 'name="email" type="email"')
        ->and($html)->not->toContain('aria-invalid', 'halogen-login-error"');

    from('/workshop/login')->post('/workshop/login', ['email' => '"><b>@example.com', 'password' => 'wrong-secret', 'remember' => '1'])->assertRedirect('/workshop/login');
    $refused = (string) get('/workshop/login')->assertOk()->getContent();
    expect($refused)->toContain('value="&quot;&gt;&lt;b&gt;@example.com"', 'aria-invalid="true"', '<p id="halogen-login-error" class="error">', 'value="1" checked')
        ->and($refused)->not->toContain('wrong-secret');

    from('/workshop/login')->post('/workshop/login', ['email' => ['x'], 'password' => 'x']);
    get('/workshop/login')->assertOk();

    from('/workshop/login')->post('/workshop/login', ['email' => user('admin')->email, 'password' => 'secret-password', 'remember' => '1'])->assertRedirect('/workshop')->assertCookie(Auth::guard()->getRecallerName());
});
