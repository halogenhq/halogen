<?php

use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('binders', function (Blueprint $table) {
            $table->id();
            $table->foreignId('binder_id')->nullable();
            $table->string('name');
            $table->string('label')->nullable();
            $table->boolean('secret')->default(false);
            $table->timestamps();
        });
        Schema::create('papers', function (Blueprint $table) {
            $table->id();
            $table->foreignId('binder_id')->nullable()->constrained();
            $table->string('title');
            $table->string('cover')->nullable();
            $table->string('cover_name')->nullable();
            $table->json('scans')->nullable();
            $table->json('scan_names')->nullable();
            $table->string('poster')->nullable();
            $table->string('receipt')->nullable();
            $table->boolean('secret')->default(false);
            $table->timestamps();
            $table->softDeletes();
        });
    }

    public function down(): void
    {
        array_map(Schema::dropIfExists(...), ['papers', 'binders']);
    }
};
