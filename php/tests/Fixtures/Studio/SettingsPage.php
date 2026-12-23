<?php

declare(strict_types=1);

namespace Halogen\Tests\Fixtures\Studio;

use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Entries\TextEntry;
use Halogen\Form\Checkbox;
use Halogen\Form\DatePicker;
use Halogen\Form\Form;
use Halogen\Form\FormState;
use Halogen\Form\Section;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Illuminate\Support\Facades\Cache;

use function Halogen\Form\field;

/** @extends FormPage<SettingsData> */
final class SettingsPage extends FormPage
{
    protected string $data = SettingsData::class;

    public function ability(): string
    {
        return 'open-settings';
    }

    public function submitAbility(): string
    {
        return 'change-settings';
    }

    public function cluster(): string
    {
        return SiteCluster::class;
    }

    public function navigationSort(): int
    {
        return 1;
    }

    public function headerActions(): array
    {
        return [PurgeCache::class];
    }

    public function form(Columns $settings): Form
    {
        return Form::make([
            Section::make('Publication')->schema([
                TextInput::make($settings->name)->required()->maxLength(20)->hintAction(Shout::class)
                    ->afterStateUpdated(fn (FormState $state) => $state->set($settings->tagline, "About {$state->get($settings->name)}")),
                TextInput::make($settings->tagline)->visibleWhen(field($settings->is_open)->isTrue()),
                DatePicker::make($settings->opens_on),
                Select::enum($settings->status),
                Checkbox::make($settings->is_open),
            ]),
            TextInput::make($settings->api_key)->password(),
            TextInput::make($settings->fee)->integer()->visibleFor('see-fee'),
            TextEntry::computed('length', fn (SettingsData $data): string => mb_strlen($data->name).' letters'),
        ]);
    }

    public function mount(): SettingsData
    {
        /** @var SettingsData */
        return Cache::get('settings', new SettingsData('The Forge', 'Written well', fee: 5));
    }

    public function version(): string
    {
        return hash('xxh32', serialize($this->mount()));
    }

    public function submit(Input $data): ?Notification
    {
        Cache::forever('settings', $data);

        return null;
    }
}
