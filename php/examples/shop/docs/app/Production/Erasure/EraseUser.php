<?php

declare(strict_types=1);

namespace Docs\Production\Erasure;

use App\Models\User;
// #region production/personal-data/forget-user
use Halogen\Accounts\PersonalData;

final readonly class EraseUser
{
    public function __construct(private PersonalData $data) {}

    public function handle(User $user): void
    {
        $this->data->forget(User::class, $user->id);
        $user->delete();
    }
}
// #endregion production/personal-data/forget-user
