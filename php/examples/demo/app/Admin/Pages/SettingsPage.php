<?php

declare(strict_types=1);

namespace App\Admin\Pages;

use App\Admin\Actions\InviteStaff;
use App\Admin\Actions\PurgeCache;
use App\Admin\Actions\RebuildSearchIndex;
use App\Admin\Actions\SendTestEmail;
use App\Admin\Clusters\WebsiteCluster;
use App\Settings\PublicationSettings;
use Halogen\Action\ActionGroup;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Columns;
use Halogen\Form\CodeEditor;
use Halogen\Form\Form;
use Halogen\Form\Section;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Schema\Icon;
use Halogen\Schema\Language;
use Halogen\Settings\SettingsPage as EditsSettings;

/** @extends EditsSettings<PublicationSettings> */
#[Navigation(icon: Icon::Settings, sort: 1)]
final class SettingsPage extends EditsSettings
{
    protected string $data = PublicationSettings::class;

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

    public function headerActions(): array
    {
        return [ActionGroup::make([InviteStaff::class, PurgeCache::class, RebuildSearchIndex::class])->label(__('Tools'))->icon(Icon::Wrench)->button()->outlined()];
    }

    public function form(Columns $settings): Form
    {
        return Form::make([
            Section::make(__('Publication'))->aside()->columns(2)->schema([
                TextInput::make($settings->site_name)->required()->maxLength(100),
                TextInput::make($settings->tagline)->maxLength(255),
                TextInput::make($settings->contact_email)
                    ->email()
                    ->required()
                    ->helperText(__("Also the sender of the magazine's emails"))
                    ->hintAction(SendTestEmail::class)
                    ->columnSpanFull(),
                Toggle::make($settings->comments_enabled_by_default)->label(__('Open new posts for comments'))->columnSpanFull(),
            ]),
            Section::make(__('Search engines'))->description(__('Helps search engines show the magazine'))->aside()->schema([
                CodeEditor::make($settings->structured_data)->language(Language::Json),
            ]),
        ]);
    }
}
