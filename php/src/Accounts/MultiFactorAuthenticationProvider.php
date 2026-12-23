<?php

declare(strict_types=1);

namespace Halogen\Accounts;

use Halogen\Action\Item;
use Halogen\Action\PageAction;
use Illuminate\Contracts\Auth\Authenticatable;
use SensitiveParameter;
use Symfony\Component\HttpKernel\Exception\TooManyRequestsHttpException;

/** A second factor of the application's own, whose codes the user types at the challenge. */
interface MultiFactorAuthenticationProvider
{
    /** In kebab case, such as `sms`. The panel's URLs hold it. */
    public function id(): string;

    /** What the challenge and the profile call it, in the reader's language. */
    public function label(): string;

    public function isEnabled(Authenticatable $user): bool;

    /** How many characters a code has. */
    public function codeLength(): int;

    /**
     * Sends the user a code, where the provider does.
     *
     * @return bool Whether it sent one.
     *
     * @throws TooManyRequestsHttpException When the user asked for too many.
     */
    public function sendCode(MultiFactorChallenge $challenge): bool;

    /** Whether the answer passes. It then passes no more. */
    public function verify(MultiFactorChallenge $challenge, #[SensitiveParameter] string $answer): bool;

    /**
     * What the profile offers for it, such as an action that turns it on. Each asks the user to confirm their password.
     *
     * @return list<Item|class-string<PageAction<*>>>
     */
    public function actions(): array;
}
