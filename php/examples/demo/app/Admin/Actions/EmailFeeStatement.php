<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Documents\FeeStatement;
use App\Models\User;
use Halogen\Documents\EmailDocument;

/** @extends EmailDocument<User> */
final class EmailFeeStatement extends EmailDocument
{
    protected string $document = FeeStatement::class;
}
