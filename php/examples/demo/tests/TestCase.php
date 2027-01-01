<?php

declare(strict_types=1);

namespace Tests;

use Halogen\Files\Uploads;
use Halogen\Network\Dns;
use Halogen\Testing\InteractsWithPanels;
use Halogen\Webhooks\AssertsWebhooks;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Contracts\Config\Repository;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Foundation\Testing\RefreshDatabaseState;
use Illuminate\Foundation\Testing\TestCase as BaseTestCase;
use Illuminate\Support\Facades\ParallelTesting;
use Illuminate\Support\Facades\Storage;

/** The Forge on its seed. */
abstract class TestCase extends BaseTestCase
{
    use AssertsWebhooks;
    use InteractsWithPanels;
    use RefreshDatabase;

    // They name the key of the next record, and a server's sequence goes on after a rollback.
    private const array COUNTING_CASES = ['actions/replicate', 'activity-log/links-of-a-new-record', 'writes/ready-from-the-start'];

    protected bool $seed = true;

    /** @var array<string, string> A write goes over whatever its record holds, unless its test names a version. */
    protected $defaultHeaders = ['If-Match' => '*'];

    /** @var array<array-key, mixed> */
    private array $replaced = [];

    public function createApplication(): Application
    {
        // Laravel reads the environment as it boots, and this array first, which a parallel run fills for its processes.
        foreach ($this->environment() as $name => $value) {
            $this->replaced[$name] = $_SERVER[$name] ?? null;
            $_SERVER[$name] = $value;
        }

        $app = parent::createApplication();
        // The readiness route keeps its result in files, which outlive a test.
        $app->make(Repository::class)->set('cache.stores.file.driver', 'array');
        // A post that comes out calls the seed's partner, whose host no test looks up.
        $app->instance(Dns::class, new class extends Dns
        {
            public function addresses(string $host): array
            {
                return [];
            }
        });

        return $app;
    }

    /** An admin and an editor have a second factor, which a test of another page takes as passed. */
    public function actingAs(Authenticatable $user, $guard = null): static
    {
        parent::actingAs($user, $guard);

        return $this->withSecondFactorPassed($user, $guard);
    }

    protected function beforeRefreshingDatabase(): void
    {
        // The limit of an export's download goes on after its test.
        set_time_limit(0);
        if (in_array($this->providedData()[0] ?? null, self::COUNTING_CASES, true)) {
            RefreshDatabaseState::$migrated = false;
        }
        // The seed runs once and writes files, so they outlive a test, in a directory for each process of a parallel run.
        $root = storage_path('framework/testing/forge'.ParallelTesting::token());
        foreach (['local', 'public'] as $disk) {
            Storage::set($disk, Storage::createLocalDriver(['root' => "{$root}/{$disk}", 'serve' => $disk === 'local']));
        }
        Storage::disk('local')->deleteDirectory(Uploads::DIRECTORY);
    }

    protected function tearDown(): void
    {
        parent::tearDown();
        foreach ($this->replaced as $name => $value) {
            if ($value === null) {
                unset($_SERVER[$name]);
            } else {
                $_SERVER[$name] = $value;
            }
        }
    }

    /** @return array<array-key, string> The environment that a test names in its data, or that of its HTTP case. */
    private function environment(): array
    {
        $case = $this->providedData()[0] ?? null;
        if (is_array($case)) {
            return array_filter($case, is_string(...));
        }

        return [
            // Octane empties the array between two requests.
            ...(getenv('FORGE_OCTANE') === '1' ? ['CACHE_STORE' => 'database'] : []),
            ...(is_string($case) && in_array($case, ForgeCases::read()->names(), true) ? ForgeCases::read()->env($case) : []),
        ];
    }
}
