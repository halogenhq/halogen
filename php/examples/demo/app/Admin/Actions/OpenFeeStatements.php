<?php

declare(strict_types=1);

namespace App\Admin\Actions;

use App\Documents\FeeStatement;
use App\Models\User;
use Halogen\Documents\OpenDocuments;

/** @extends OpenDocuments<User> */
final class OpenFeeStatements extends OpenDocuments
{
    protected string $document = FeeStatement::class;
}
