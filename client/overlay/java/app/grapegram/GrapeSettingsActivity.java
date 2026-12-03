package app.grapegram;

import android.content.Context;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.view.Gravity;
import android.view.View;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;

import org.telegram.messenger.AndroidUtilities;
import org.telegram.messenger.BuildConfig;
import org.telegram.messenger.R;
import org.telegram.messenger.browser.Browser;
import org.telegram.ui.ActionBar.ActionBar;
import org.telegram.ui.ActionBar.BaseFragment;
import org.telegram.ui.ActionBar.Theme;
import org.telegram.ui.Components.LayoutHelper;
import org.telegram.ui.Components.UItem;
import org.telegram.ui.Components.UniversalAdapter;
import org.telegram.ui.Components.UniversalRecyclerView;
import org.telegram.ui.SettingsActivity.SettingCell;

import java.util.ArrayList;

import app.exteraless.ai.ui.AiSettingsActivity;
import app.exteraless.plugins.ui.PluginsActivity;
import app.exteraless.settings.OpenExteraAppearanceActivity;
import app.exteraless.settings.OpenExteraAyuMomentsActivity;
import app.exteraless.settings.OpenExteraCloudActivity;
import app.exteraless.settings.OpenExteraChatsActivity;
import app.exteraless.settings.OpenExteraGeneralActivity;
import app.exteraless.settings.OpenExteraOtherActivity;

/** grapeGram settings hub. Uses Telegram's theme palette so Monet colors stay in sync. */
public class GrapeSettingsActivity extends BaseFragment {

    private static final int ID_APPEARANCE = 1;
    private static final int ID_CHATS = 2;
    private static final int ID_AYU = 3;
    private static final int ID_AI = 4;
    private static final int ID_PLUGINS = 5;
    private static final int ID_CREDITS = 7;
    private static final int ID_GENERAL = 8;
    private static final int ID_OTHER = 9;
    private static final int ID_CLOUD = 10;
    private static final int ID_SOURCE = 12;

    private UniversalRecyclerView listView;

    @Override
    public View createView(Context context) {
        setHasOwnBackground(true);
        GrapeBadgeBridge.syncCachedAsync(context.getApplicationContext());

        actionBar.setBackButtonImage(R.drawable.ic_ab_back);
        actionBar.setAllowOverlayTitle(true);
        actionBar.setTitle("grapeGram");
        actionBar.setActionBarMenuOnItemClick(new ActionBar.ActionBarMenuOnItemClick() {
            @Override
            public void onItemClick(int id) {
                if (id == -1) {
                    finishFragment();
                }
            }
        });

        FrameLayout contentView = new FrameLayout(context);
        contentView.setBackgroundColor(getThemedColor(Theme.key_windowBackgroundGray));

        // Material You-style tonal surface: quiet chrome, dynamic theme colors, original grape mark.
        LinearLayout hero = new LinearLayout(context);
        hero.setOrientation(LinearLayout.HORIZONTAL);
        hero.setGravity(Gravity.CENTER_VERTICAL);
        hero.setPadding(AndroidUtilities.dp(18), AndroidUtilities.dp(16),
                AndroidUtilities.dp(18), AndroidUtilities.dp(16));
        GradientDrawable heroBackground = new GradientDrawable();
        heroBackground.setColor(getThemedColor(Theme.key_windowBackgroundWhite));
        heroBackground.setCornerRadius(AndroidUtilities.dp(24));
        heroBackground.setStroke(AndroidUtilities.dp(1), getThemedColor(Theme.key_divider));
        hero.setBackground(heroBackground);

        ImageView logo = new ImageView(context);
        logo.setImageResource(R.drawable.grape_icon_original);
        logo.setScaleType(ImageView.ScaleType.FIT_CENTER);
        hero.addView(logo, LayoutHelper.createLinear(68, 68));

        LinearLayout titleBlock = new LinearLayout(context);
        titleBlock.setOrientation(LinearLayout.VERTICAL);
        titleBlock.setGravity(Gravity.CENTER_VERTICAL);
        titleBlock.setPadding(AndroidUtilities.dp(16), 0, 0, 0);

        TextView heroTitle = new TextView(context);
        heroTitle.setText("grapeGram");
        heroTitle.setTextColor(getThemedColor(Theme.key_windowBackgroundWhiteBlackText));
        heroTitle.setTextSize(23);
        heroTitle.setTypeface(Typeface.create("sans-serif-medium", Typeface.NORMAL));
        titleBlock.addView(heroTitle, LayoutHelper.createLinear(
                LayoutHelper.WRAP_CONTENT, LayoutHelper.WRAP_CONTENT));

        TextView heroSubtitle = new TextView(context);
        heroSubtitle.setText("свой клиент Telegram");
        heroSubtitle.setTextColor(getThemedColor(Theme.key_windowBackgroundWhiteGrayText2));
        heroSubtitle.setTextSize(14);
        titleBlock.addView(heroSubtitle, LayoutHelper.createLinear(
                LayoutHelper.WRAP_CONTENT, LayoutHelper.WRAP_CONTENT, 0, 3, 0, 0));

        String buildInfo = "версия " + BuildConfig.BUILD_VERSION_STRING;
        if (BuildConfig.BUILD_COMMIT_ID != null && !BuildConfig.BUILD_COMMIT_ID.isEmpty()) {
            buildInfo += "  ·  " + BuildConfig.BUILD_COMMIT_ID;
        }
        TextView heroBuild = new TextView(context);
        heroBuild.setText(buildInfo);
        heroBuild.setTextColor(getThemedColor(Theme.key_windowBackgroundWhiteGrayText2));
        heroBuild.setTextSize(11);
        titleBlock.addView(heroBuild, LayoutHelper.createLinear(
                LayoutHelper.WRAP_CONTENT, LayoutHelper.WRAP_CONTENT, 0, 5, 0, 0));

        hero.addView(titleBlock, new LinearLayout.LayoutParams(0,
                LayoutHelper.WRAP_CONTENT, 1f));
        contentView.addView(hero, LayoutHelper.createFrame(
                LayoutHelper.MATCH_PARENT, 104, Gravity.TOP, 16, 12, 16, 0));

        listView = new UniversalRecyclerView(this, this::fillItems, this::onClick, null);
        listView.setSections();
        listView.adapter.setApplyBackground(false);
        listView.setSectionsDrawBackground(true);
        contentView.addView(listView, LayoutHelper.createFrame(
                LayoutHelper.MATCH_PARENT, LayoutHelper.MATCH_PARENT,
                Gravity.TOP, 0, 128, 0, 0));
        actionBar.setAdaptiveBackground(listView);

        fragmentView = contentView;
        return fragmentView;
    }

    private void fillItems(ArrayList<UItem> items, UniversalAdapter adapter) {
        items.add(UItem.asHeader("Внешний вид"));
        items.add(row(ID_APPEARANCE, R.drawable.settings_account,
                "Оформление", "темы, анимации и Material You"));
        items.add(row(ID_AYU, R.drawable.settings_folders,
                "AyuMoments", "истории и статусы"));
        items.add(UItem.asShadow(null));

        items.add(UItem.asHeader("Поведение"));
        items.add(row(ID_GENERAL, R.drawable.msg_media,
                "Общие", "переводчик, сеть и уведомления"));
        items.add(row(ID_CHATS, R.drawable.msg_media,
                "Чаты", "сообщения, медиа и оформление"));
        items.add(row(ID_OTHER, R.drawable.msg_fave,
                "Другое", "эксперименты и резервные копии"));
        items.add(UItem.asShadow(null));

        items.add(UItem.asHeader("Интеллект и расширения"));
        items.add(row(ID_AI, R.drawable.msg_bot,
                "AI", "провайдеры и модели"));
        items.add(row(ID_PLUGINS, R.drawable.settings_premium,
                "Плагины", "установка, разрешения, исходники и анализ"));
        items.add(UItem.asShadow(null));

        items.add(UItem.asHeader("О приложении"));
        items.add(row(ID_CLOUD, R.drawable.cloud_sync,
                "Облако", "резервная копия настроек"));
        items.add(row(ID_CREDITS, R.drawable.settings_ask,
                "Авторы и благодарности", "Cherrygram · exteraGram · exteraless"));
        items.add(UItem.asShadow(null));

        items.add(UItem.asHeader("Ссылки"));
        items.add(row(ID_SOURCE, R.drawable.settings_account,
                "Исходный код", "GitHub"));
        items.add(UItem.asShadow(null));
    }

    private UItem row(int id, int icon, String title, String subtitle) {
        int accent = getThemedColor(Theme.key_profile_verifiedBackground);
        return SettingCell.Factory.of(id, accent, accent, icon, title, subtitle);
    }

    private void onClick(UItem item, View view, int position, float x, float y) {
        switch (item.id) {
            case ID_APPEARANCE:
                presentFragment(new OpenExteraAppearanceActivity());
                break;
            case ID_AYU:
                presentFragment(new OpenExteraAyuMomentsActivity());
                break;
            case ID_GENERAL:
                presentFragment(new OpenExteraGeneralActivity());
                break;
            case ID_CHATS:
                presentFragment(new OpenExteraChatsActivity());
                break;
            case ID_OTHER:
                presentFragment(new OpenExteraOtherActivity());
                break;
            case ID_AI:
                presentFragment(new AiSettingsActivity());
                break;
            case ID_PLUGINS:
                presentFragment(new PluginsActivity());
                break;
            case ID_CLOUD:
                presentFragment(new OpenExteraCloudActivity());
                break;
            case ID_CREDITS:
                presentFragment(new GrapeCreditsActivity());
                break;
            case ID_SOURCE:
                Browser.openUrl(getParentActivity(), "https://github.com/kesakuuta/grapeGram");
                break;
            default:
                break;
        }
    }

}
