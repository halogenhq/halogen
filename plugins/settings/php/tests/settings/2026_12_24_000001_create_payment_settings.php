<?php

declare(strict_types=1);

use Spatie\LaravelSettings\Migrations\SettingsMigration;

return new class extends SettingsMigration
{
    public function up(): void
    {
        $this->migrator->add('payments.provider', 'stripe');
        $this->migrator->addEncrypted('payments.api_key', 'sk_live_old_4821');
        // Asks every settings class for its group, a tenant's too.
        $this->migrator->update('payments.provider', fn (string $provider): string => $provider);
    }
};
