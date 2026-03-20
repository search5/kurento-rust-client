<xsl:stylesheet version="3.0"
  xmlns:xsl="http://www.w3.org/1999/XSL/Transform"
  xmlns:xs="http://www.w3.org/2001/XMLSchema"
  xmlns:map="http://www.w3.org/2005/xpath-functions/map"
  xmlns:array="http://www.w3.org/2005/xpath-functions/array"
  xmlns:kmd="http://kurento.org/kmd"
  expand-text="yes">

<!-- ============================================================
     Named template: rs-complex-type
     Generates ENUM or REGISTER (struct) for a complexType.
     ============================================================ -->
<xsl:template name="rs-complex-type">
  <xsl:param name="ct" as="map(*)"/>
  <xsl:param name="module_name" as="xs:string"/>
  <xsl:param name="remote_names" as="xs:string*"/>

  <xsl:variable name="doc" select="if (map:contains($ct, 'doc')) then string($ct?doc) else ''"/>

  <xsl:text>###FILE:{kmd:snake(string($ct?name))}.rs###&#xA;</xsl:text>
  <xsl:text>// AUTO-GENERATED from {$module_name}.kmd.json — do not edit manually&#xA;</xsl:text>
  <xsl:text>use serde::{{Deserialize, Serialize}};&#xA;</xsl:text>
  <xsl:text>#[allow(unused_imports)]&#xA;</xsl:text>
  <xsl:text>use super::*;&#xA;&#xA;</xsl:text>

  <xsl:choose>
    <!-- ENUM -->
    <xsl:when test="$ct?typeFormat = 'ENUM'">
      <xsl:if test="$doc != ''">
        <xsl:value-of select="kmd:rsdoc($doc, '')"/>
      </xsl:if>
      <xsl:text>#[allow(non_camel_case_types)]&#xA;</xsl:text>
      <xsl:text>#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]&#xA;</xsl:text>
      <xsl:text>pub enum {$ct?name} {{&#xA;</xsl:text>
      <xsl:variable name="vals" select="$ct?values"/>
      <xsl:for-each select="1 to array:size($vals)">
        <xsl:variable name="v" select="array:get($vals, .)"/>
        <xsl:text>    #[serde(rename = "{$v}")]&#xA;</xsl:text>
        <xsl:text>    {$v},&#xA;</xsl:text>
      </xsl:for-each>
      <xsl:text>}}&#xA;</xsl:text>
    </xsl:when>

    <!-- REGISTER -->
    <xsl:otherwise>
      <xsl:if test="$doc != ''">
        <xsl:value-of select="kmd:rsdoc($doc, '')"/>
      </xsl:if>
      <xsl:text>#[allow(non_camel_case_types)]&#xA;</xsl:text>
      <xsl:text>#[derive(Debug, Clone, Serialize, Deserialize)]&#xA;</xsl:text>
      <xsl:text>pub struct {$ct?name} {{&#xA;</xsl:text>
      <xsl:variable name="props" select="$ct?properties"/>
      <xsl:for-each select="1 to array:size($props)">
        <xsl:variable name="p" select="array:get($props, .)"/>
        <xsl:variable name="is_optional" select="map:contains($p, 'optional') and $p?optional = true()"/>
        <xsl:variable name="pdoc" select="if (map:contains($p, 'doc')) then string($p?doc) else ''"/>
        <xsl:variable name="field_name" select="kmd:rs_ident(string($p?name))"/>
        <xsl:variable name="orig_name" select="string($p?name)"/>
        <xsl:if test="$pdoc != ''">
          <xsl:value-of select="kmd:rsdoc($pdoc, '    ')"/>
        </xsl:if>
        <xsl:if test="$field_name != $orig_name">
          <xsl:text>    #[serde(rename = "{$orig_name}")]&#xA;</xsl:text>
        </xsl:if>
        <xsl:if test="$is_optional">
          <xsl:text>    #[serde(skip_serializing_if = "Option::is_none")]&#xA;</xsl:text>
        </xsl:if>
        <xsl:text>    pub {$field_name}: {kmd:rs_field_type(string($p?type), $remote_names, $is_optional)},&#xA;</xsl:text>
      </xsl:for-each>
      <xsl:text>}}&#xA;</xsl:text>
    </xsl:otherwise>
  </xsl:choose>
  <xsl:text>&#xA;###FILE_BOUNDARY###&#xA;</xsl:text>
</xsl:template>

</xsl:stylesheet>
