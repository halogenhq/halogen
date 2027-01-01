<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Documents\FeeStatement;
use App\Models\User;
use Halogen\Documents\RemakeDocument;

/** @extends RemakeDocument<User> */
final class RemakeFeeStatement extends RemakeDocument
{
    protected string $document = FeeStatement::class;
}
