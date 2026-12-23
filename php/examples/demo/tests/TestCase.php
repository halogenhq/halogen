<?php

declare(strict_types=1);

namespace Tests;

use Halogen\Files\Uploads;
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Foundation\Testing\RefreshDatabaseState;
use Illuminate\Foundation\Testing\TestCase as BaseTestCase;
use Illuminate\Support\Facades\Storage;

/** The Forge on its seed. */
abstract class TestCase extends BaseTestCase
{
    use InteractsWithPanels;
    use RefreshDatabase;

    // It names the key of the next meetup, and a server's sequence goes on after a rollback.
    private const string COUNTING_CASE = 'actions/replicate';

    protected bool $seed = true;

    /** @var array<array-key, mixed> */
    private array $replaced = [];

    public function createApplication(): Application
    {
        // Laravel reads the environment as it boots.
        foreach ($this->environment() as $name => $value) {
            $this->replaced[$name] = $_ENV[$name] ?? null;
            $_ENV[$name] = $value;
        }

        return parent::createApplication();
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
        if (($this->providedData()[0] ?? null) === self::COUNTING_CASE) {
            RefreshDatabaseState::$migrated = false;
        }
        // Emptied between tests, a disk would lose the files of the seed, which runs once.
        Storage::persistentFake('local')->deleteDirectory(Uploads::DIRECTORY);
        Storage::persistentFake('public');
    }

    protected function tearDown(): void
    {
        parent::tearDown();
        foreach ($this->replaced as $name => $value) {
            if ($value === null) {
                unset($_ENV[$name]);
            } else {
                $_ENV[$name] = $value;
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
