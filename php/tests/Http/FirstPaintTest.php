<?php

declare(strict_types=1);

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
