<?php

declare(strict_types=1);

namespace App\Admin;

use App\Mail\ConfirmSubscription;
use Halogen\EmailTexts\EmailTextResource;

/** The words of the email that confirms a reader's address, which each title has of its own. */
final class ConfirmationEmailResource extends EmailTextResource
{
    protected string $email = ConfirmSubscription::class;
}
