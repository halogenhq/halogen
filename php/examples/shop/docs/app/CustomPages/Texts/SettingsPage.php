<?php

declare(strict_types=1);

namespace Docs\CustomPages\Texts;

use App\Models\Setting;
use Docs\CustomPages\Settings\StoreSettings;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Section;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Schema\Icon;
use Illuminate\Support\Facades\Auth;

/** @extends FormPage<StoreSettings> */
final class SettingsPage extends FormPage
{
    protected string $data = StoreSettings::class;

    public function ability(): string
    {
        return 'view-panel';
    }

    public function submitAbility(): string
    {
        return 'change-settings';
    }

    public function navigationIcon(): Icon
    {
        return Icon::Settings;
    }

    public function form(Columns $settings): Form
    {
        return Form::make([
            Section::make('Store')->aside()->schema([
                TextInput::make($settings->store_name)->required()->maxLength(100),
                TextInput::make($settings->support_email)->email()->required(),
            ]),
            Section::make('Shipping')->aside()->schema([
                TextInput::make($settings->free_shipping_threshold)
                    ->label('Free shipping from')
                    ->numeric()
                    ->nullable()
                    ->prefix('$')
                    ->minValue(0)
                    ->helperText('Leave it empty when shipping is never free.'),
            ]),
        ]);
    }

    public function mount(): StoreSettings
    {
        $setting = Setting::current();

        return new StoreSettings($setting->store_name, $setting->support_email, $setting->free_shipping_threshold);
    }

    public function submit(Input $data): ?Notification
    {
        Setting::current()->forceFill([
            'store_name' => $data->store_name,
            'support_email' => $data->support_email,
            'free_shipping_threshold' => $data->free_shipping_threshold,
        ])->save();

        return null;
    }

    // #region panels/pages/7
    public function title(): string
    {
        return Setting::current()->store_name.' settings';
    }

    public function navigationLabel(): string
    {
        return 'Settings';
    }

    public function subheading(): ?string
    {
        return Auth::user()?->isAdmin() ? null : 'Ask an admin to change these.';
    }

    public function submitLabel(): string
    {
        return 'Save the settings';
    }
    // #endregion panels/pages/7
}
