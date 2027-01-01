<?php

declare(strict_types=1);

use App\Enums\Role;
use Halogen\Health\HealthSummary;
use Illuminate\Support\Facades\Artisan;
use Tests\TestCase;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\get;
use function Pest\Laravel\post;

it('brings what the panel boots with, as each plugin of the host does', function (string $plugin) {
    TestCase::assertPluginConforms($plugin);
})->with(['health', 'backup', 'operations', 'webhooks', 'feature-flags']);

it('shows an admin the last mornings\' checks, and runs them again', function () {
    actAs(Role::Admin);
    $page = get('/admin/forge/health')->assertOk();

    expect($page->inertiaProps('table.records.total'))->toBe(3)
        ->and($page->inertiaProps('table.records.data.0.status'))->toBe('passed')
        ->and($page->inertiaProps('table.records.data.1.status'))->toBe('warning')
        ->and($page->inertiaProps('table.records.data.1.problems'))->toBe('Disk space used');
    post('/admin/forge/health/actions/run-health-checks')->assertRedirect()->assertSessionHasNoErrors();
    expect(get('/admin/forge/health')->inertiaProps('table.records.total'))->toBe(4);
});

it('leaves what Health sums up out of the editor-in-chief\'s morning', function () {
    /** @var TestCase $this */
    actAs(Role::Admin);

    forge($this)->get()->assertWidgetHidden(HealthSummary::class);
});

it('opens the host\'s pages to those who keep it', function (string $page, array $readers) {
    foreach (Role::cases() as $role) {
        actingAs(persona($role));
        get("/admin/forge/{$page}")->assertStatus(in_array($role, $readers, true) ? 200 : 403);
    }
})->with([
    ['health', [Role::Admin]],
    ['backups', [Role::Admin]],
    ['generated-documents', [Role::Admin]],
    ['operations/queues', [Role::Admin, Role::Editor]],
    ['operations/failed-jobs', [Role::Admin, Role::Editor]],
    ['operations/finished-jobs', [Role::Admin, Role::Editor]],
    ['operations/batches', [Role::Admin, Role::Editor]],
    ['operations/schedule', [Role::Admin, Role::Editor]],
    ['operations/operations-tasks', [Role::Admin, Role::Editor]],
    ['operations/feature-flags', [Role::Admin, Role::Editor]],
    ['operations/webhooks', [Role::Admin, Role::Editor]],
    ['operations/webhook-deliveries', [Role::Admin, Role::Editor]],
    ['operations/received-webhooks', [Role::Admin, Role::Editor]],
]);

it('schedules what the plugins read of the host', function () {
    Artisan::call('schedule:list');

    expect(Artisan::output())->toContain('health:check', 'backup:clean', 'backup:run --isolated', 'backup:monitor');
});
