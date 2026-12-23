<?php

declare(strict_types=1);

namespace Docs\CustomPages\Store;

// #region panels/pages/settings-store
use App\Models\Setting;

final class SettingsStore
{
    public function load(): StoreSettings
    {
        $setting = Setting::current();

        return new StoreSettings($setting->store_name, $setting->support_email);
    }

    public function version(): string
    {
        return (string) Setting::query()->lockForUpdate()->firstOrFail()->updated_at;
    }

    public function save(StoreSettings $settings): void
    {
        $setting = Setting::current()->forceFill([
            'store_name' => $settings->store_name,
            'support_email' => $settings->support_email,
        ]);
        if ($settings->payment_gateway_key !== null) {
            $setting->forceFill(['payment_gateway_key' => $settings->payment_gateway_key]);
        }
        $setting->save();
    }
}
// #endregion panels/pages/settings-store
