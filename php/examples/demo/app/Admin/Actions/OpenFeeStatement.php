<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Documents\FeeStatement;
use App\Models\User;
use Halogen\Documents\OpenDocument;

/** @extends OpenDocument<User> */
final class OpenFeeStatement extends OpenDocument
{
    protected string $document = FeeStatement::class;
}
