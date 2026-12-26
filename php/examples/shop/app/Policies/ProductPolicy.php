<?php

declare(strict_types=1);

namespace App\Policies;

use App\Models\Product;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class ProductPolicy
{
    use KeepsCatalog;

    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Product $product): bool
    {
        return true;
    }

    public function create(User $user): Response
    {
        return $this->keepsCatalog($user);
    }

    public function update(User $user, Product $product): Response
    {
        return $this->keepsCatalog($user);
    }

    public function delete(User $user, Product $product): Response
    {
        return $this->keepsCatalog($user);
    }

    // #region infolists/entry-basics/9
    public function viewCost(User $user): bool
    {
        return $user->isAdmin();
    }
    // #endregion infolists/entry-basics/9

    // #region resources/drafts-and-publishing/ability
    public function publish(User $user): bool
    {
        return $user->isAdmin();
    }
    // #endregion resources/drafts-and-publishing/ability

    // #region actions/placing-actions/3
    public function archiveSoldOut(User $user): Response
    {
        return $this->keepsCatalog($user);
    }
    // #endregion actions/placing-actions/3

    // #region tables/layout/6
    public function readCatalogOnly(User $user): bool
    {
        return ! $user->isAdmin();
    }
    // #endregion tables/layout/6
}
