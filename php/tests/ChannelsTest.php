<?php

declare(strict_types=1);

use Halogen\Broadcasting\Channels;

it('names the channels of a panel', function () {
    expect(Channels::under('/admin/desk', 'forge')?->resource('shop/orders'))->toBe('halogen.admin;desk.forge.shop;orders')
        ->and(Channels::under('', null)?->navigation())->toBe('halogen-navigation.root')
        ->and(Channels::under('admin', null)?->record('posts', 'a_b-1'))->toBe('halogen.admin.posts.a_b-1')
        ->and(Channels::under('admin', null)?->host('news'))->toBe('news');
});

it('names no channel after a key that could name another', function (string $key) {
    expect(Channels::under('admin', null)?->record('posts', $key))->toBeNull();
})->with(['', '5.1', '5 1', "5\n", 'é', '5:1', str_repeat('a', 200)]);

it('names no channel after a tenant that could name another', function (string $tenant) {
    expect(Channels::under('admin', $tenant))->toBeNull();
})->with(['', 'a.b', 'a b', 'é']);

it('says what keeps an event of the application from its channel', function (string $channel, bool $hasTenants, ?string $problem) {
    $said = Channels::problem($channel, $hasTenants);
    $problem === null ? expect($said)->toBeNull() : expect($said)->toContain($problem);
})->with([
    ['comments.{tenant}', true, null],
    ['comments', false, null],
    ['comments', true, 'add the tenant'],
    ['comments.{tenant}', false, 'the panel has none'],
    ['{tenant}.{tenant}', true, 'twice'],
    ['comments.{post}', false, "isn't a channel's name"],
    ['comments-{tenant}', true, "isn't a channel's name"],
    ['halogen.admin.posts', false, "the panel's own"],
    ['halogen-user.1', false, "the panel's own"],
    ['', false, "isn't a channel's name"],
]);
