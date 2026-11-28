package app.grapegram;

import android.content.Context;
import android.graphics.Typeface;
import android.graphics.drawable.GradientDrawable;
import android.view.Gravity;
import android.view.View;
import android.view.ViewGroup;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.TextView;

import androidx.annotation.NonNull;
import androidx.recyclerview.widget.RecyclerView;

import org.telegram.messenger.AndroidUtilities;
import org.telegram.messenger.BuildConfig;
import org.telegram.messenger.R;
import org.telegram.messenger.browser.Browser;
import org.telegram.ui.ActionBar.Theme;
import org.telegram.ui.Cells.TextInfoPrivacyCell;
import org.telegram.ui.Cells.TextSettingsCell;
import org.telegram.ui.Components.RecyclerListView;

import tw.nekomimi.nekogram.settings.BaseNekoSettingsActivity;
import tw.nekomimi.nekogram.ui.cells.HeaderCell;

/** Full credits page: upstream projects, communities, design and license. */
public class GrapeCreditsActivity extends BaseNekoSettingsActivity {

    private static final int TYPE_GRAPE_HERO = 100;
    private int heroRow;
    private static final String CHERRYGRAM = "https://github.com/arsLan4k1390/Cherrygram";
    private static final String EXTERAGRAM = "https://github.com/exteraSquad/exteraGram";
    private static final String EXTERALESS = "https://github.com/exteraless/exteraless";

    private int projectsHeaderRow;
    private int cherrygramRow;
    private int exteraGramRow;
    private int exteralessRow;
    private int projectsShadowRow;
    private int communitiesHeaderRow;
    private int cherrygramChannelRow;
    private int cherrygramSupportRow;
    private int exteraGramChannelRow;
    private int exteraGramChatRow;
    private int exteralessChannelRow;
    private int communitiesShadowRow;
    private int designHeaderRow;
    private int designRow;
    private int studioRow;
    private int designShadowRow;
    private int licenseHeaderRow;
    private int licenseRow;
    private int licenseShadowRow;

    @Override
    protected void updateRows() {
        super.updateRows();
        heroRow = addRow();
        projectsHeaderRow = addRow();
        cherrygramRow = addRow();
        exteraGramRow = addRow();
        exteralessRow = addRow();
        projectsShadowRow = addRow();
        communitiesHeaderRow = addRow();
        cherrygramChannelRow = addRow();
        cherrygramSupportRow = addRow();
        exteraGramChannelRow = addRow();
        exteraGramChatRow = addRow();
        exteralessChannelRow = addRow();
        communitiesShadowRow = addRow();
        designHeaderRow = addRow();
        designRow = addRow();
        studioRow = addRow();
        designShadowRow = addRow();
        licenseHeaderRow = addRow();
        licenseRow = addRow();
        licenseShadowRow = addRow();
    }

    @Override
    protected String getActionBarTitle() {
        return "Авторы и благодарности";
    }

    @Override
    protected void onItemClick(View view, int position, float x, float y) {
        String url = null;
        if (position == cherrygramRow) {
            url = CHERRYGRAM;
        } else if (position == exteraGramRow) {
            url = EXTERAGRAM;
        } else if (position == exteralessRow) {
            url = EXTERALESS;
        } else if (position == cherrygramChannelRow) {
            url = "https://t.me/cherrygram";
        } else if (position == cherrygramSupportRow) {
            url = "https://t.me/CherrygramSupport";
        } else if (position == exteraGramChannelRow) {
            url = "https://t.me/exteraGram";
        } else if (position == exteraGramChatRow) {
            url = "https://t.me/exteraChat";
        } else if (position == exteralessChannelRow) {
            url = "https://t.me/exteraless";
        } else if (position == designRow) {
            url = "https://t.me/the8055u";
        } else if (position == studioRow) {
            url = "https://t.me/BlueprintDsgn";
        }
        if (url != null) {
            Browser.openUrl(getParentActivity(), url);
        }
    }

    @Override
    protected BaseListAdapter createAdapter(Context context) {
        return new ListAdapter(context);
    }

    private View createHeroView(Context context) {
        LinearLayout card = new LinearLayout(context);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setGravity(Gravity.CENTER);
        card.setPadding(AndroidUtilities.dp(20), AndroidUtilities.dp(20),
                AndroidUtilities.dp(20), AndroidUtilities.dp(20));
        GradientDrawable background = new GradientDrawable(
                GradientDrawable.Orientation.TL_BR,
                new int[]{0xFF171020, 0xFF291638, 0xFF49204F});
        background.setCornerRadius(AndroidUtilities.dp(26));
        card.setBackground(background);
        card.setClipToOutline(true);

        FrameLayout iconFrame = new FrameLayout(context);
        GradientDrawable iconBackground = new GradientDrawable();
        iconBackground.setShape(GradientDrawable.OVAL);
        iconBackground.setColor(0x33FFFFFF);
        iconBackground.setStroke(AndroidUtilities.dp(1), 0x55FFFFFF);
        iconFrame.setBackground(iconBackground);
        ImageView icon = new ImageView(context);
        icon.setImageResource(R.drawable.grape_icon_original);
        icon.setScaleType(ImageView.ScaleType.FIT_CENTER);
        icon.setPadding(AndroidUtilities.dp(8), AndroidUtilities.dp(8),
                AndroidUtilities.dp(8), AndroidUtilities.dp(8));
        iconFrame.addView(icon, new android.widget.FrameLayout.LayoutParams(
                AndroidUtilities.dp(76), AndroidUtilities.dp(76), Gravity.CENTER));
        card.addView(iconFrame, new LinearLayout.LayoutParams(
                AndroidUtilities.dp(92), AndroidUtilities.dp(92)));

        TextView title = new TextView(context);
        title.setText("grapeGram");
        title.setTextColor(0xFFFFFFFF);
        title.setTextSize(25);
        title.setTypeface(Typeface.create("sans-serif", Typeface.BOLD));
        title.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams titleParams = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        titleParams.topMargin = AndroidUtilities.dp(10);
        card.addView(title, titleParams);

        TextView tagline = new TextView(context);
        tagline.setText("Твой Telegram. Твои правила.");
        tagline.setTextColor(0xDDE9DDF5);
        tagline.setTextSize(13);
        tagline.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams taglineParams = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        taglineParams.topMargin = AndroidUtilities.dp(3);
        card.addView(tagline, taglineParams);

        String version = BuildConfig.BUILD_VERSION_STRING;
        String commit = BuildConfig.BUILD_COMMIT_ID;
        String details = "v" + version + (commit == null || commit.isEmpty() ? "" : "  ·  " + commit);
        TextView build = new TextView(context);
        build.setText(details);
        build.setTextColor(0xBFFFFFFF);
        build.setTextSize(12);
        build.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams buildParams = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        buildParams.topMargin = AndroidUtilities.dp(8);
        card.addView(build, buildParams);

        LinearLayout.LayoutParams cardParams = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, AndroidUtilities.dp(224));
        cardParams.leftMargin = AndroidUtilities.dp(16);
        cardParams.rightMargin = AndroidUtilities.dp(16);
        cardParams.topMargin = AndroidUtilities.dp(14);
        cardParams.bottomMargin = AndroidUtilities.dp(10);
        card.setLayoutParams(cardParams);
        return card;
    }

    private class ListAdapter extends BaseListAdapter {

        ListAdapter(Context context) {
            super(context);
        }

        @Override
        public void onBindViewHolder(@NonNull RecyclerView.ViewHolder holder, int position, boolean partial) {
            switch (holder.getItemViewType()) {
                case TYPE_GRAPE_HERO:
                    break;
                case TYPE_SHADOW:
                    holder.itemView.setBackground(Theme.getThemedDrawable(mContext,
                            R.drawable.greydivider, Theme.key_windowBackgroundGrayShadow));
                    break;
                case TYPE_HEADER: {
                    HeaderCell headerCell = (HeaderCell) holder.itemView;
                    if (position == projectsHeaderRow) {
                        headerCell.setText("Проекты");
                    } else if (position == communitiesHeaderRow) {
                        headerCell.setText("Сообщества");
                    } else if (position == designHeaderRow) {
                        headerCell.setText("Дизайн");
                    } else if (position == licenseHeaderRow) {
                        headerCell.setText("Лицензия");
                    }
                    break;
                }
                case TYPE_INFO_PRIVACY: {
                    TextInfoPrivacyCell cell = (TextInfoPrivacyCell) holder.itemView;
                    cell.setBackground(Theme.getThemedDrawable(mContext,
                            R.drawable.greydivider, Theme.key_windowBackgroundGrayShadow));
                    if (position == licenseRow) {
                        cell.setText("grapeGram распространяется под GPL-3.0. "
                                + "Upstream-проекты не поддерживают grapeGram и не связаны с ним.");
                    }
                    break;
                }
                case TYPE_SETTINGS: {
                    TextSettingsCell cell = (TextSettingsCell) holder.itemView;
                    if (position == cherrygramRow) {
                        cell.setTextAndValue("Cherrygram", "основа клиента · GitHub", true);
                    } else if (position == exteraGramRow) {
                        cell.setTextAndValue("exteraGram", "плагины и настройки · GitHub", true);
                    } else if (position == exteralessRow) {
                        cell.setTextAndValue("exteraless", "базовая сборка · GitHub", true);
                    } else if (position == cherrygramChannelRow) {
                        cell.setTextAndValue("Канал Cherrygram", "@cherrygram", true);
                    } else if (position == cherrygramSupportRow) {
                        cell.setTextAndValue("Поддержка Cherrygram", "@CherrygramSupport", true);
                    } else if (position == exteraGramChannelRow) {
                        cell.setTextAndValue("Канал exteraGram", "@exteraGram", true);
                    } else if (position == exteraGramChatRow) {
                        cell.setTextAndValue("Чат exteraGram", "@exteraChat", true);
                    } else if (position == exteralessChannelRow) {
                        cell.setTextAndValue("Канал exteraless", "@exteraless", true);
                    } else if (position == designRow) {
                        cell.setTextAndValue("Иконки и дизайн", "@the8055u", true);
                    } else if (position == studioRow) {
                        cell.setTextAndValue("Студия дизайна", "@BlueprintDsgn", false);
                    }
                    break;
                }
                default:
                    break;
            }
        }

        @Override
        public RecyclerListView.Holder onCreateViewHolder(@NonNull ViewGroup parent, int viewType) {
            if (viewType == TYPE_GRAPE_HERO) {
                return new RecyclerListView.Holder(createHeroView(mContext));
            }
            return super.onCreateViewHolder(parent, viewType);
        }

        @Override
        public int getItemViewType(int position) {
            if (position == heroRow) {
                return TYPE_GRAPE_HERO;
            }
            if (position == projectsHeaderRow || position == communitiesHeaderRow
                    || position == designHeaderRow || position == licenseHeaderRow) {
                return TYPE_HEADER;
            }
            if (position == projectsShadowRow || position == communitiesShadowRow
                    || position == designShadowRow || position == licenseShadowRow) {
                return TYPE_SHADOW;
            }
            if (position == licenseRow) {
                return TYPE_INFO_PRIVACY;
            }
            return TYPE_SETTINGS;
        }
    }
}
