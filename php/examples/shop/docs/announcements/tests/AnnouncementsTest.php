<?php

namespace Acme\Announcements\Tests;

// #region test-and-deploy/test-extensions/tests-own-user
class AnnouncementsTest extends TestCase
{
    protected function defineEnvironment($app): void
    {
        $app['config']->set('auth.providers.users.model', Colleague::class);
    }

    public function test_the_plugin_conforms(): void
    {
        $this->assertPluginConforms('announcements');
    }

    public function test_a_reader_opens_the_list_and_publishes_nothing(): void
    {
        $this->actingAs(new Colleague(['id' => 1, 'edits' => false]));

        $this->get('/admin/announcements')->assertOk();
        $this->get('/admin/announcements/create')->assertForbidden();
    }

    public function test_an_editor_publishes(): void
    {
        $this->actingAs(new Colleague(['id' => 2, 'edits' => true]));

        $this->get('/admin/announcements/create')->assertOk();
    }
}
// #endregion test-and-deploy/test-extensions/tests-own-user
