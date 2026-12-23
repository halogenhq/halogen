<?php

declare(strict_types=1);

use App\Enums\Role;
use App\Models\Publication;
use App\Models\User;
use App\Notifications\Invitation;
use Halogen\Accounts\EmailAuthenticationCode;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\Notification;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\from;
use function Pest\Laravel\get;
use function Pest\Laravel\post;
use function Pest\Laravel\postJson;

it('asks a colleague whose second factor an admin reset to set one up again', function () {
    Notification::fake();
    [$admin, $editor] = [persona(Role::Admin), persona(Role::Editor)];
    $reset = fn (User $member): string => "/admin/forge/staff/{$member->id}/actions/reset-multi-factor-authentication";
    actingAs($editor);
    postJson($reset($admin))->assertForbidden();
    actingAs($admin);
    postJson($reset($admin))->assertForbidden();
    expect(get("/admin/forge/staff/{$editor->id}/edit")->assertOk()->inertiaProps('record.multi_factor_authentication'))->toBe('on');
    from('/admin/forge/staff')->post($reset($editor))->assertRedirect('/admin/forge/staff');
    expect($editor->refresh()->hasSecondFactor())->toBeFalse();

    Auth::logout();
    session()->invalidate();
    $setUp = '/admin/multi-factor-authentication/set-up';
    post('/admin/login', ['email' => $editor->email, 'password' => 'password'])->assertRedirect('/admin');
    get('/admin/forge/posts')->assertRedirect($setUp);
    from($setUp)->post('/admin/multi-factor-authentication/email/codes')->assertRedirect($setUp);
    $sent = Notification::sent($editor, EmailAuthenticationCode::class)->sole();
    assert($sent instanceof EmailAuthenticationCode);
    from($setUp)->post('/admin/multi-factor-authentication/email', ['code' => $sent->code])->assertRedirect($setUp);
    expect(get($setUp)->inertiaProps('continueUrl'))->toBe(url('/admin/forge/posts'));
    get('/admin/forge/posts')->assertOk();
});

it('logs an editor in with the code of their app', function () {
    $editor = persona(Role::Editor);
    post('/admin/login', ['email' => $editor->email, 'password' => 'password'])->assertRedirect('/admin/multi-factor-authentication/challenge');
    post('/admin/multi-factor-authentication/challenge', ['code' => TestCase::appAuthenticationCode($editor)])->assertRedirect('/admin');
    get('/admin/forge/posts')->assertOk();
});

it('mails a new colleague where to set their password', function () {
    Notification::fake();
    actingAs(persona(Role::Admin));
    post('/admin/forge/staff', ['name' => 'Gia Huynh', 'email' => 'gia@example.com', 'role' => 'author', 'categories' => []])->assertSessionHasNoErrors();

    $colleague = User::query()->where('email', 'gia@example.com')->sole();
    expect($colleague->publications()->pluck('slug')->all())->toBe(['forge'])->and(Publication::query()->count())->toBeGreaterThan(1);
    Notification::assertSentTo($colleague, Invitation::class, fn (Invitation $mail): bool => str_contains((string) $mail->toMail($colleague)->render(), url('/admin/forgot-password')));
});
