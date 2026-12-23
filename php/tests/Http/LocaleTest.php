<?php

declare(strict_types=1);

use Halogen\Tests\AgendaTestCase;
use Halogen\Tests\Fixtures\Agenda\Talk;
use Halogen\Tests\Fixtures\Models\User;
use Illuminate\Support\Facades\Session;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

uses(AgendaTestCase::class);

/** @param array<string, string> $attributes */
function visitor(array $attributes): User
{
    return User::query()->forceCreate(['name' => 'Ada', 'email' => uniqid().'@example.com', 'password' => 'secret', 'role' => 'admin', ...$attributes])->refresh();
}

it('answers each user in their language, and leaves the application in its own', function () {
    actingAs(visitor(['locale' => 'vi']));
    $page = wire(propsOf(get('/agenda/talks/create'), 'ResourcesCreateProps'));
    $fields = shownFields(data_get($page, 'resource.form.components'));

    expect(data_get($page, 'panel.locale'))->toBe('vi')->and($fields['title']['label'] ?? null)->toBe('Tên')->and($fields['level']['label'] ?? null)->toBe('Cấp độ')
        ->and(app()->getLocale())->toBe('en');
    postJson('/agenda/talks', ['is_remote' => true, 'link' => 'x', 'level' => 'none', 'fee' => 5, 'sponsor' => 'x'])->assertJsonValidationErrors([
        'title' => 'Trường tên là bắt buộc.', 'level' => 'Cấp độ đã chọn không hợp lệ.',
    ]);

    Session::flush();
    actingAs(visitor(['locale' => 'fr_CA']));
    get('/agenda/talks/create')->assertSee('<html lang="en"', escape: false);
    Session::flush();
    actingAs(visitor(['locale' => '../vi']));
    get('/agenda/talks/create')->assertSee('<html lang="en"', escape: false);
});

it('answers a guest in the browser\'s language, by the panel\'s own messages', function () {
    $english = get('/agenda/login', ['Accept-Language' => 'en'])->assertSee('<html lang="en"', escape: false);
    get('/agenda/login', ['Accept-Language' => 'vi-VN,vi;q=0.9'])->assertSee('<html lang="vi"', escape: false)->assertSee('/agenda/lang/vi.js?id=', escape: false);

    $messages = fn (string $url): array => (array) json_decode(substr((string) get($url)->assertOk()->getContent(), strlen('export default '), -2), true);
    $shipped = (array) json_decode((string) file_get_contents(dirname(__DIR__, 2).'/resources/lang/vi.json'), true);
    expect($messages('/agenda/lang/vi.js'))->toEqual([...$shipped, 'auth.login.failed' => 'Sai rồi.', 'validation.attributes.title' => 'tên', 'validation.attributes.level' => 'cấp độ'])
        ->and($messages('/admin/lang/vi.js'))->toEqual($shipped);
    get('/agenda/lang/vi-XX.js')->assertNotFound();

    post('/agenda/login', ['email' => 'nobody@example.com', 'password' => 'x'], ['Accept-Language' => 'vi', 'Accept' => 'application/json'])->assertJsonPath('errors.email.0', 'Sai rồi.');
    expect($english->getContent())->not->toContain('vi.js');
});

it('shows and reads the times of a user in one zone, the list and the form alike', function (?string $own, string $zone, string $refused) {
    actingAs(visitor(array_filter(['timezone' => $own])));
    $talk = Talk::query()->create(['title' => 'Rust', 'starts_at' => '2026-06-01 02:00:00']);

    $list = wire(propsOf(get('/agenda/talks'), 'ResourcesIndexProps'));
    $form = wire(propsOf(get("/agenda/talks/{$talk->id}/edit"), 'ResourcesEditProps'));
    expect(data_get($list, 'panel.timezone'))->toBe($zone)->and(data_get($form, 'panel.timezone'))->toBe($zone)
        ->and(data_get($list, 'records.data.0.starts_at'))->toBe('2026-06-01T02:00:00.000000Z')
        ->and(data_get($form, 'record.starts_at'))->toBe('2026-06-01T02:00:00Z')
        ->and(shownFields(data_get($form, 'resource.form.components'))['starts_at'])->not->toHaveKey('timezone');

    $errors = (array) postJson('/agenda/talks', ['title' => 'x', 'starts_at' => $refused, 'level' => 'basic'])->assertUnprocessable()->json('errors');
    expect($errors)->toHaveKey('starts_at');
})->with([
    'the panel\'s' => [null, 'Asia/Ho_Chi_Minh', '2026-06-01T02:10:00Z'],
    'their own' => ['Europe/Berlin', 'Europe/Berlin', '2026-06-01T02:10:00Z'],
    // Half past in UTC is a quarter to in Kathmandu.
    'a zone with minutes' => ['Asia/Kathmandu', 'Asia/Kathmandu', '2026-06-01T02:30:00Z'],
    'no zone at all' => ['Mars/Olympus', 'Asia/Ho_Chi_Minh', '2026-06-01T02:10:00Z'],
]);
