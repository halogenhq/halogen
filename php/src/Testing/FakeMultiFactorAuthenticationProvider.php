<?php

declare(strict_types=1);

namespace Halogen\Testing;

use Halogen\Accounts\MultiFactorAuthenticationProvider;
use Halogen\Accounts\MultiFactorChallenge;
use Illuminate\Contracts\Auth\Authenticatable;
use PHPUnit\Framework\Assert;
use SensitiveParameter;

/**
 * A second factor that sends nothing and takes one code, in place of the application's own:
 *
 *     $this->app->instance(TextMessages::class, $fake = new FakeMultiFactorAuthenticationProvider('sms'));
 *     $fake->enable($user);
 */
final class FakeMultiFactorAuthenticationProvider implements MultiFactorAuthenticationProvider
{
    /** @var list<string> */
    private array $enabled = [];

    /** @var list<string> */
    private array $prepared = [];

    /** @var list<string> */
    private array $verified = [];

    public function __construct(private readonly string $id, private readonly string $code = '123456') {}

    /** Turns it on for the user, whom the challenge then asks for the code. */
    public function enable(Authenticatable $user): self
    {
        $this->enabled[] = self::key($user);

        return $this;
    }

    public function assertPreparedFor(Authenticatable $user): void
    {
        Assert::assertContains(self::key($user), $this->prepared, "The provider [{$this->id}] sent the user no code.");
    }

    public function assertVerifiedFor(Authenticatable $user): void
    {
        Assert::assertContains(self::key($user), $this->verified, "The user passed no challenge of the provider [{$this->id}].");
    }

    public function assertNothingPrepared(): void
    {
        Assert::assertSame([], $this->prepared, "The provider [{$this->id}] sent a code.");
    }

    public function id(): string
    {
        return $this->id;
    }

    public function label(): string
    {
        return $this->id;
    }

    public function isEnabled(Authenticatable $user): bool
    {
        return in_array(self::key($user), $this->enabled, true);
    }

    public function codeLength(): int
    {
        return strlen($this->code);
    }

    public function sendCode(MultiFactorChallenge $challenge): bool
    {
        $this->prepared[] = self::key($challenge->user);

        return true;
    }

    public function verify(MultiFactorChallenge $challenge, #[SensitiveParameter] string $answer): bool
    {
        if (! hash_equals($this->code, $answer)) {
            return false;
        }
        $this->verified[] = self::key($challenge->user);

        return true;
    }

    public function actions(): array
    {
        return [];
    }

    private static function key(Authenticatable $user): string
    {
        $id = $user->getAuthIdentifier();

        return is_scalar($id) ? (string) $id : '';
    }
}
