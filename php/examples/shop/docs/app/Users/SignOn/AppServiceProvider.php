<?php

declare(strict_types=1);

namespace Docs\Users\SignOn;

// #region users-and-access/index/guard-1
use App\Models\User;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\ServiceProvider;

final class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        Auth::viaRequest('sign-on', fn (Request $request): ?User => User::query()->firstWhere('id', $request->session()->get('employee')));
    }
}
// #endregion users-and-access/index/guard-1
