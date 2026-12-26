<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('users', function (Blueprint $table) {
            $table->id();
            $table->string('name');
            $table->string('email')->unique();
            $table->timestamp('email_verified_at')->nullable();
            $table->string('password');
            $table->string('role')->default('reader');
            $table->boolean('is_admin')->default(false);
            $table->rememberToken();
            $table->timestamps();
        });
        Schema::create('articles', function (Blueprint $table) {
            $table->id();
            $table->foreignId('author_id')->constrained('users');
            $table->foreignId('editor_id')->nullable()->constrained('users');
            $table->foreignUuid('form_id')->nullable();
            $table->string('title');
            $table->string('slug')->unique();
            $table->string('subtitle')->nullable();
            $table->string('tone')->default('');
            $table->text('body');
            $table->text('excerpt')->nullable();
            $table->string('status')->default('draft');
            $table->boolean('featured')->default(true);
            $table->boolean('pinned')->default(false);
            $table->integer('words')->default(0);
            $table->unsignedInteger('position')->nullable();
            $table->decimal('fee')->nullable();
            $table->json('tags')->nullable();
            $table->string('token')->nullable();
            $table->text('notes')->nullable();
            $table->nullableMorphs('source');
            $table->string('desk')->nullable();
            $table->time('goes_out_at')->nullable();
            $table->dateTime('published_at')->nullable();
            $table->date('embargo_on')->nullable();
            $table->dateTime('reviewed_at')->nullable();
            $table->timestamps();
            $table->softDeletes();
        });
        Schema::create('forms', function (Blueprint $table) {
            $table->uuid('id')->primary();
            $table->string('question');
        });
        Schema::create('chapters', function (Blueprint $table) {
            $table->id();
            $table->integer('title');
        });
    }
};
