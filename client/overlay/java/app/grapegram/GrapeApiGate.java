package app.grapegram;

import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.text.InputType;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.Toast;

import org.telegram.ui.ActionBar.AlertDialog;
import org.telegram.ui.ActionBar.BaseFragment;
import org.telegram.ui.LaunchActivity;

import tw.nekomimi.nekogram.helpers.AppRestartHelper;
import tw.nekomimi.nekogram.NekoXConfig;
import tw.nekomimi.nekogram.utils.AndroidUtil;
import org.telegram.messenger.PushListenerController;

/** Required on first launch: user supplies their own api_id / api_hash from my.telegram.org. */
public final class GrapeApiGate {

    private static final String PREFS = "nekox_config";
    private static boolean shown;

    private GrapeApiGate() {
    }

    public static boolean hasKeys() {
        Context c = org.telegram.messenger.ApplicationLoader.applicationContext;
        if (c == null) {
            return false;
        }
        SharedPreferences p = c.getSharedPreferences(PREFS, Context.MODE_PRIVATE);
        String hash = p.getString("custom_app_hash", "");
        return p.getInt("custom_api", 0) == 3
                && p.getInt("custom_app_id", 0) != 0
                && hash != null && hash.length() == 32;
    }

    public static void maybeAsk(BaseFragment fragment) {
        if (hasKeys() || shown || fragment == null) {
            return;
        }
        Context context = fragment.getParentActivity();
        if (context == null) {
            return;
        }
        shown = true;

        EditText idInput = new EditText(context);
        idInput.setInputType(InputType.TYPE_CLASS_NUMBER);
        idInput.setHint("api_id (my.telegram.org)");
        EditText hashInput = new EditText(context);
        hashInput.setInputType(InputType.TYPE_CLASS_TEXT);
        hashInput.setHint("api_hash (32 символа)");

        LinearLayout box = new LinearLayout(context);
        box.setOrientation(LinearLayout.VERTICAL);
        int pad = org.telegram.messenger.AndroidUtilities.dp(20);
        box.setPadding(pad, pad / 2, pad, pad);
        box.addView(idInput);
        box.addView(hashInput);

        AlertDialog gateDialog = new AlertDialog.Builder(context)
                .setTitle("grapeGram — API ключи")
                .setMessage("Введите свои api_id и api_hash с my.telegram.org → API Development Tools. "
                        + "Ключи сохраняются только на этом устройстве. Без них вход невозможен.")
                .setView(box)
                .setPositiveButton("Сохранить и перезапустить", (dialog, which) -> {
                    String idText = idInput.getText().toString().trim();
                    String hash = hashInput.getText().toString().trim();
                    int id;
                    try {
                        id = Integer.parseInt(idText);
                    } catch (NumberFormatException e) {
                        id = 0;
                    }
                    if (id <= 0 || !hash.matches("[0-9a-fA-F]{32}")) {
                        Toast.makeText(context, "Нужны api_id (число) и api_hash (32 символа)",
                                Toast.LENGTH_LONG).show();
                        shown = false;
                        maybeAsk(fragment);
                        return;
                    }
                    // Update NekoXConfig's in-memory fields as well as its persisted
                    // preferences. Writing SharedPreferences alone leaves the current
                    // process on the default API until the user opens the three-dot menu.
                    NekoXConfig.customApi = NekoXConfig.API_TYPE_CUSTOM;
                    NekoXConfig.customAppId = id;
                    NekoXConfig.customAppHash = hash;
                    // Commit synchronously: the following rebirth kills this process.
                    // SharedPreferences.apply() is asynchronous and could lose the
                    // credentials if the process exits before the disk write finishes.
                    boolean saved = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit()
                            .putInt("custom_api", NekoXConfig.API_TYPE_CUSTOM)
                            .putInt("custom_app_id", id)
                            .putString("custom_app_hash", hash)
                            .commit();
                    if (!saved) {
                        Toast.makeText(context, "Не удалось сохранить API-ключи", Toast.LENGTH_LONG).show();
                        shown = false;
                        return;
                    }
                    AndroidUtil.setPushService(false);
                    PushListenerController.reconcilePushRegistration();
                    AppRestartHelper.triggerRebirth(context, new Intent(context, LaunchActivity.class));
                })
                .create();
        gateDialog.setCanCancel(false);
        gateDialog.show();
    }
}
