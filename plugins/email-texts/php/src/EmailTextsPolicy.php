<?php

declare(strict_types=1);

namespace Halogen\EmailTexts;

use Illuminate\Auth\Access\Response;
use Illuminate\Contracts\Auth\Access\Gate;
use Illuminate\Contracts\Auth\Authenticatable;

/** Who reads the texts, who changes them and who sends a test, as the application's gate answers. */
final readonly class EmailTextsPolicy
{
    public function __construct(private Gate $gate) {}

    public function viewAny(Authenticatable $user): Response
    {
        return $this->gate->forUser($user)->inspect('viewEmailTexts');
    }

    public function view(Authenticatable $user): Response
    {
        return $this->viewAny($user);
    }

    public function update(Authenticatable $user): Response
    {
        return $this->also($user, 'manageEmailTexts');
    }

    /** To any address, so the application may answer for it alone. */
    public function sendTest(Authenticatable $user): Response
    {
        return $this->also($user, $this->gate->has('sendTestEmails') ? 'sendTestEmails' : 'manageEmailTexts');
    }

    private function also(Authenticatable $user, string $ability): Response
    {
        $sees = $this->viewAny($user);

        return $sees->allowed() ? $this->gate->forUser($user)->inspect($ability) : $sees;
    }
}
