<?php

namespace Docs\Quickstart;

// #region getting-started/quickstart/policy
use App\Models\Product;
use App\Models\User;
use Illuminate\Auth\Access\Response;

class ProductPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function view(User $user, Product $product): bool
    {
        return true;
    }

    public function create(User $user): bool
    {
        return true;
    }

    public function update(User $user, Product $product): bool
    {
        return true;
    }

    // A product leaves the catalog once it has sold out.
    public function delete(User $user, Product $product): Response
    {
        return $product->stock === 0
            ? Response::allow()
            : Response::deny('Sell out a product before you delete it.');
    }
}
// #endregion getting-started/quickstart/policy
