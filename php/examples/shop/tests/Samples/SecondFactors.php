<?php

declare(strict_types=1);

namespace Tests\Samples;

use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use Docs\Users\Profile\ProfilePage;
use Halogen\Accounts\EmailAuthentication;
use Halogen\Accounts\MultiFactorAuthentication;
use Tests\ServesPanel;

/** Shop's panel, whose users may turn on emailed codes and passkeys. */
final class SecondFactors
{
    public static function serve(): void
    {
        ServesPanel::serve(ServesPanel::panel()->profile(ProfilePage::class)
            ->multiFactorAuthentication(MultiFactorAuthentication::make()->email(EmailAuthentication::make())->passkeys())
            ->resources([
                OrderResource::class, OrderItemResource::class, CustomerResource::class, ProductResource::class, CategoryResource::class, TagResource::class,
            ]));
    }
}
