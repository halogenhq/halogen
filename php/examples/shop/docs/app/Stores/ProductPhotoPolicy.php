<?php

declare(strict_types=1);

namespace Docs\Stores;

// #region resources/record-stores/2
use App\Models\Product;
use App\Models\ProductPhoto;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class ProductPhotoPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, ProductPhoto $photo): bool
    {
        return true;
    }

    public function delete(User $user, ProductPhoto $photo): Response
    {
        if (! $user->isAdmin()) {
            return Response::deny('Only an admin deletes a photo.');
        }

        return Product::query()->whereJsonContains('images', "products/{$photo->name}")->exists()
            ? Response::deny('A product shows this photo: remove it from the product first.')
            : Response::allow();
    }
}
// #endregion resources/record-stores/2
