<?php

declare(strict_types=1);

namespace Halogen\Barcodes\Tests;

final class ProductPolicy
{
    public function viewAny(Member $user): bool
    {
        return true;
    }

    public function view(Member $user, Product $product): bool
    {
        return $product->name !== 'Secret' || $user->name === 'Ada';
    }

    public function create(Member $user): bool
    {
        return true;
    }

    public function update(Member $user, Product $product): bool
    {
        return true;
    }

    public function delete(Member $user, Product $product): bool
    {
        return true;
    }
}
