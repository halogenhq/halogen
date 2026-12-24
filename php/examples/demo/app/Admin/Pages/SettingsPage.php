<?php

declare(strict_types=1);

namespace App\Admin\Pages;

use App\Admin\Actions\InviteStaff;
use App\Admin\Actions\PurgeCache;
use App\Admin\Actions\RebuildSearchIndex;
use App\Admin\Actions\SendTestEmail;
use App\Admin\Clusters\WebsiteCluster;
use App\Models\PublicationSettings;
use Halogen\Action\ActionGroup;
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\CodeEditor;
use Halogen\Form\Form;
use Halogen\Form\Section;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Schema\Icon;
use Halogen\Schema\Language;

/** @extends FormPage<SettingsData> */
final class SettingsPage extends FormPage
{
    protected string $data = SettingsData::class;

    public function ability(): string
    {
        return 'view-settings';
    }

    public function submitAbility(): string
    {
        return 'update-settings';
    }

    public function cluster(): string
    {
        return WebsiteCluster::class;
    }

    public function navigationIcon(): Icon
    {
        return Icon::Settings;
    }

    public function navigationSort(): int
    {
        return 1;
    }

    public function headerActions(): array
    {
        return [ActionGroup::make([InviteStaff::class, PurgeCache::class, RebuildSearchIndex::class])->label(__('Tools'))->icon(Icon::Wrench)->button()->outlined()];
    }

    public function form(Columns $settings): Form
    {
        return Form::make([
            Section::make(__('Publication'))->description(__("The magazine's name, and where readers write to."))->aside()->columns(2)->schema([
                TextInput::make($settings->site_name)->required()->maxLength(100),
                TextInput::make($settings->tagline)->maxLength(255),
                TextInput::make($settings->contact_email)
                    ->email()
                    ->required()
                    ->helperText(__("Where readers write to, and the sender of the magazine's mail."))
                    ->hintAction(SendTestEmail::class)
                    ->columnSpanFull(),
                Toggle::make($settings->comments_enabled_by_default)->label(__('Open new posts for comments'))->columnSpanFull(),
            ]),
            Section::make(__('Search engines'))->description(__("The publisher's JSON-LD, which the website embeds in every page."))->aside()->schema([
                CodeEditor::make($settings->structured_data)->language(Language::Json),
            ]),
        ]);
    }

    public function mount(): SettingsData
    {
        $settings = PublicationSettings::current();

        return new SettingsData($settings->site_name, $settings->tagline, $settings->contact_email, $settings->comments_enabled_by_default, $settings->structured_data);
    }

    public function version(): string
    {
        return (string) PublicationSettings::current()->lock_version;
    }

    public function submit(Input $data): ?Notification
    {
        $settings = PublicationSettings::current();
        $settings->forceFill([
            'site_name' => $data->site_name,
            'tagline' => $data->tagline,
            'contact_email' => $data->contact_email,
            'comments_enabled_by_default' => $data->comments_enabled_by_default,
            'structured_data' => $data->structured_data,
            'lock_version' => $settings->lock_version + 1,
        ])->save();

        return null;
    }
}
