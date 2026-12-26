<?php

use Spatie\LaravelSettings\Migrations\SettingsMigration;

return new class extends SettingsMigration
{
    public function up(): void
    {
        $this->migrator->add('publication.site_name', 'The Forge');
        $this->migrator->add('publication.tagline', null);
        $this->migrator->add('publication.contact_email', 'newsroom@example.com');
        $this->migrator->add('publication.comments_enabled_by_default', true);
        $this->migrator->add('publication.structured_data', null);
    }
};
