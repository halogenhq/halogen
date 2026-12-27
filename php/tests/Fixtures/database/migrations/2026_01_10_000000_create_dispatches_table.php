<?php

declare(strict_types=1);

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('dispatches', function (Blueprint $table) {
            $table->id();
            $table->foreignId('publication_id')->constrained();
            $table->string('headline');
            $table->text('body')->nullable();
            $table->text('memo')->nullable();
            // Room for the field that a discussion's prompt cuts.
            $table->string('status', 10_001)->default('draft');
            $table->boolean('is_secret')->default(false);
            $table->timestamps();
            $table->softDeletes();
        });
    }

    public function down(): void
    {
        Schema::dropIfExists('dispatches');
    }
};
