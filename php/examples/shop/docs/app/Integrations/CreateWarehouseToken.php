<?php

declare(strict_types=1);

namespace Docs\Integrations;

// #region integrations/access/create
use App\Models\User;
use Halogen\Ai\AccessTokens;
use Halogen\Ai\Grant;
use Halogen\Schema\AiScope;
use Illuminate\Console\Command;

final class CreateWarehouseToken extends Command
{
    protected $signature = 'shop:warehouse-token {email}';

    public function handle(AccessTokens $tokens): void
    {
        $token = $tokens->create(
            panel: 'admin',
            user: User::query()->where('email', $this->argument('email'))->firstOrFail(),
            name: 'Warehouse script',
            grant: Grant::make(AiScope::Read)->only(['orders']),
            expiresAt: now()->addWeek(),
        );

        $this->line($token->plainText);
    }
}
// #endregion integrations/access/create
